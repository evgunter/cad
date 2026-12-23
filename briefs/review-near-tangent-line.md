(ONEROUND orchestrator) You are the REVIEWER of the unit `the-line-door-refuses-a-near-tangent-line-whose-end-stands-on-the-wall` in `evgunter/cad`: a straight line's run on a plane, a cylinder or a sphere is read at its two ends and at its point nearest the axis or the centre, in place of a bisection with a budget. A FULL review. Review the FROZEN head `1541ba533905455c9aef5010a6a65998d4d86c1a` (on `oneround/near-tangent-line-wip`) and nothing later. If `git rev-parse HEAD` says otherwise, check that sha out and say so.

There is no PR yet: the unit is stacked on PR 9825, which is about to merge. **Diff against `44f3cb90ad`**, the head it branched from (+787 −149 or so over 13 files, most of it `crates/geom-brep/src/curve_face/`). What PR 9825 itself changes is reviewed and not yours.

READ FIRST, in full:
- `CLAUDE.md`, and `docs/prompts/reviewer-style-lane.md`. The second is binding.
- The item, `work/oneround/the-line-door-refuses-a-near-tangent-line-whose-end-stands-on-the-wall.md`, and the one it files, `work/oneround/a-line-beside-its-touch-on-a-cone-reads-no-meeting-at-the-end.md`.
- `crates/geom-brep/README.md`, "A curve and a face" (C5's end rule: an end owns what is joined to it); `crates/geom-core/README.md`, "Float rounding", and what it says of enclosures.
- All of `curve_face/carrier_distance.rs`; `line_quadric.rs`'s `Moved`, `Approach`, `wall_approach` and `sphere_approach`; `cross.rs`'s `place_by_runs` and its caller; `pose.rs`'s `reaches`; `line_run_rows.rs`.

CLAIMS TO FALSIFY. Each is the implementer's belief, not a finding.

C1. THREE POINTS READ THE RUN WHOLE. The signed distance from a plane, a cylinder or a sphere is convex along a straight line, so over a run it is greatest at an end and least at the run's nearest point. Check that the code reads what the argument needs in every case: the nearest point inside the run, at an end, outside it; a line through the axis or the centre; a run told either way round; a run of no length. An answer of "on" for a run that leaves the zero, or of "off" for one that never does, is a MAJOR.

C2. THE ROOT IS NOT READ. `run_reading` and `between` rest on the root being held on the surface, and `run_on` reads both ends. Find every caller of the three, and say what each holds of its root. Is there one that passes a root which is only near the surface, or a parameter that is no root? What does the reading then answer?

C3. AT `Interval`, each answer holds for every value in the enclosures: a wide root at a touch, a wide root beside a dip, one whose enclosure holds both crossings of a dip, a direction not told from the cylinder's axis, a widened radius or frame. Sample members of the enclosures and check them against the answer. The same at a dual and at a formal scalar, where these run.

C4. THE NEW PREDICATE `curve_face_end_run_nearest` is asked only after a reading in the gap, and says that the distance is monotone over the run. Is that conclusion right where it is drawn, and is it ever asked at `f64`? If it is not, does its presence cost anything there?

C5. THE ARITHMETIC NEEDS NO RE-POSING. The lane sampled an error of at most 4.7e-13 m over the box, 0.35 of the least ε (1.37e-12 m), against 80-bit arithmetic. Repeat it on your own draws, and aim at the worst: radii near the box's size, lines far from the frame's origin, slopes under 1e-3, a cylinder's axis turned off every coordinate axis. No charge, pad or slack may have come in.

C6. ONE RULE, ONE PLACE. No reader of a line's run on these surfaces has a rule of its own left: look in geom-brep, topo and sweep, `run_on_plane` and the stretch reader among them. Are `reads_as_a_line` and `line_run`'s own match kept in step by hand?

C7. WHAT MOVES. The item's 6,048 spans: 5,760 answer and match the closed form, and 288 refuse as main does. The lane also compared 208 pairs of bodies with the merge base and found every answer identical, and says it knows of no body whose result moves. Look for one, both ways: a body that builds now and did not, and, above all, one that built and does not. Use lines beside a cylinder or a sphere at slopes of 1e-3 to 0.1, at 1e-6, 1e-9 and the least ε.

C8. THE TESTS. `a_run_off_at_either_end_alone_is_off` now uses a circle, and an assertion was turned round in `end_rule_rows.rs`. Does each row still fail for the defect it was written for? The sweep file's second row asserts a refusal: is it a contract, or only today's state? Plant at least four mutants of your own.

C9. THE SENTENCES NOBODY CHANGED. Sweep for prose that still says a line's run is bisected, that a plane is a special case, or that a near-tangent line refuses.

METHOD.
- Use your own target dir outside the worktree, and confirm a `Compiling <crate>` line before trusting a run. For base against head use a second worktree of `44f3cb90ad` with its OWN target dir.
- One build at a time. Launch anything that can outlive 600 s detached (`setsid`) and poll it in the foreground. Never end your turn with work running.
- Run geom-brep's fast set at the default ε, and the unit's rows at 1e-6 and 1e-12. The slow sets are the lane's to run. Dispatch nothing.
- Build bodies, plant mutants and run things. Mark a claim you only read as read. Rows worth keeping go in your report as code the fix pass can lift.
- GitHub is `gh api` REST only (no `gh pr`, no GraphQL). Do not read any branch under `analysis/`. Do not push to the unit's branches.

THE REPORT. Write `review/near-tangent-line/report.md` on a branch of your own, cut from the frozen head and named `oneround/review-near-tangent-line-<8 hex digits you draw from /dev/urandom>`. Commit with NO Co-Authored-By trailer and no model or tool name in the message. Push it ONCE, when it is final. The report names no model. It holds:
- A VERDICT on the ladder APPROVE · APPROVE-WITH-FIXES · NOT-MERGEABLE-AS-IS · REJECT.
- Findings as MAJOR / MINOR / NOTE, numbered: the file and the item's name, two to five sentences, and a confidence. For every MAJOR say whether it is DEMONSTRATED (a red probe, a mutant, a compile-fail pin, a red CI row, a measured wrong value: give the command and the output) or BY-INSPECTION. No fixes need proposing.
- Per claim: falsified, stands (executed), or stands (read only), in one or two lines.
- Spec deviations: reported in the item or the claims above, or SILENT.
- A `## Style` section per the style lane's page. A long tail is expected.
- The rubric, each rated 1 to 5 with one line of evidence: idiom and structure; test quality; doc and comment honesty.
- What you executed, with counts, and what you only read.

Then send me (the session that created yours) at most 50 lines: the branch, the sha, the verdict, the MAJORs in one line each, and the counts. Then stop and wait; a read of the fix pass may follow.
