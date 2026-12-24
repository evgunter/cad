(ONEROUND orchestrator) You are the REVIEWER of the unit `a-line-beside-its-touch-on-a-cone-reads-no-meeting-at-the-end` in `evgunter/cad`: a straight line's run on a cone, the stretch of the line between a root and a span's end, is read in closed form, where it was not read at all. A FULL review. Review the FROZEN head `0143235b60684ac2cd1eef2e5b7312e1deb1d72b` (on `oneround/cone-line-run`) and nothing later. If `git rev-parse HEAD` says otherwise, check that sha out and say so. **Diff against `4bfd9e8e6d932e93c5e91c97d996c58313626c74`**, the main that it holds.

READ FIRST, in full:
- `CLAUDE.md`, and `docs/prompts/reviewer-style-lane.md`. The second is binding.
- The item, `work/oneround/a-line-beside-its-touch-on-a-cone-reads-no-meeting-at-the-end.md`, and the one it files, `work/oneround/a-conics-run-on-a-cone-is-read-by-its-chord-alone.md`.
- `crates/geom-brep/README.md`, "A curve and a face" (C5's end rule: an end owns what is joined to it); `crates/geom-core/README.md`, "Float rounding", and what it says of enclosures.
- All of `crates/geom-brep/src/curve_face/carrier_distance.rs`; `implicit.rs`'s cone functions; `cross.rs`'s `place_by_runs` and its caller; `cone_run_rows.rs`; row F63 of `docs/predicate-dimension-audit.md`, and `k_stats::choose_at` with what may use it.

CLAIMS TO FALSIFY. Each is the implementer's belief, not a finding.

C1. THE CLOSED FORM. On one side of the plane through the apex square to the axis, a line's elevation from the cone is convex: greatest over a run at an end, least at one point, which `ConeLine::on_side` names. Check the formula and each case it must hold in: a line that meets the axis, one parallel to it, one square to it, one as steep as the cone, one steeper, a ruling, a half angle near 0 and near a right angle. An answer of "on" for a run that leaves the zero, or of "off" for one that never does, is a MAJOR.

C2. THE SPLIT AT THE APEX. A run whose ends do not both stand past the band to one side of that plane is split where the line crosses it, and the split reads any run rightly. Try runs with an end at the apex, one or both ends in the band of the plane with no crossing between them, a line that lies in the plane or nearly so, a line that passes the apex at 0.5, 5 and 30 ε, and a run of no length there.

C3. NOTHING RESTS ON THE CHOICE. Which of the two readings is taken (`curve_face_end_run_apex`) is kept off the decision log, on the ground that both are right wherever either is used. Find a run that is answered one way as a single stretch and another way as a split. Is a choice kept off the log what the ledger's other rows mean by one? Is a refusal that a user would want named now lost?

C4. AT `Interval`, each answer holds for every value in the enclosures: a wide root, a widened half angle, apex or axis, a line not told from as steep as the cone, a crossing enclosed widely, an enclosure that spans both nappes. The two readings of the least distance are each sound alone; sample members and check both. The same at a dual and at a formal scalar, where these run.

C5. `Stretch` REPLACES THE CYLINDER'S AND THE SPHERE'S OWN READING, and no answer moves there: the lane read 240,000 draws alike on both heads. The case of a line parallel to a cylinder's axis is now read by its end tangents in place of a drift bound. A random draw seldom reaches it, so aim there, at `Interval` above all: is anything read on that was not, and is it right?

C6. THE ARITHMETIC NEEDS NO RE-POSING. Measure the error of the least and the end elevations against more digits, over the box: cones with the apex far from the frame's origin, half angles near both ends of their range, lines within 1e-6 rad of the cone's own steepness over 100 m, slopes under 1e-3 to the surface. Compare with the least ε (1.37e-12 m). No charge, pad or slack may have come in.

C7. WHO ELSE READS THIS. `end_reading`, `ends_agree`, `run_on`, `run_reading` and `between` all see a cone now. For each caller in geom-brep, topo and sweep, say what it did for a line on a cone before and what it does now. An end given a meeting whose vertex is decided off the cone is now refused as a contradiction: can a sound body reach that?

C8. WHAT MOVES. The lane found about 1,300 refusals that became answers in 56,000 spans at each ε, no answer that became a refusal, and no Boolean that moved in 168 cone/block pairs, none of which builds. In the 443 fast rows of topo and sweep whose names hold a cone, the new reading answers 915 runs, all of them off the cone: no body is known whose run is on it. Look for a body that moves, both ways, above all one that built and does not: a cone or a tapered boss with a block's edge, a chamfer or another cone beside it, at 1e-6, 1e-9 and 1e-12.

C9. THE TESTS. For each row in `cone_run_rows.rs`, and each row changed in `end_rule_rows.rs` and `line_run_rows.rs`: can it go red, and does it still fail for the defect that it was written for? Plant at least four mutants of your own.

C10. THE SENTENCES NOBODY CHANGED. Sweep for prose that still says that a cone has no run reading, that a cone's chord alone is read, or that only a cylinder and a sphere have the closed form.

METHOD.
- Use your own target dir outside the worktree, and confirm a `Compiling <crate>` line before trusting a run. For base against head use a second worktree of `4bfd9e8e6d932e93c5e91c97d996c58313626c74` with its OWN target dir.
- One build at a time. Launch anything that can outlive 600 s detached (`setsid`) and poll it in the foreground. Never end your turn with work running.
- Run geom-brep's fast set at the default ε, and the unit's rows at 1e-6 and 1e-12 (this branch admits 1e-12). The slow sets are the lane's to run. Dispatch nothing.
- Build bodies, plant mutants and run things. Mark a claim you only read as read. Rows worth keeping go in your report as code the fix pass can lift.
- GitHub is `gh api` REST only (no `gh pr`, no GraphQL). Do not read any branch under `analysis/`. Do not push to the unit's branches.

THE REPORT. Write `review/cone-run/report.md` on a branch of your own, cut from the frozen head and named `oneround/review-cone-run-<8 hex digits you draw from /dev/urandom>`. Commit with NO Co-Authored-By trailer and no model or tool name in the message. Push it ONCE, when it is final. The report names no model. It holds:
- A VERDICT on the ladder APPROVE · APPROVE-WITH-FIXES · NOT-MERGEABLE-AS-IS · REJECT.
- Findings as MAJOR / MINOR / NOTE, numbered: the file and the item's name, two to five sentences, and a confidence. For every MAJOR say whether it is DEMONSTRATED (a red probe, a mutant, a compile-fail pin, a red CI row, a measured wrong value: give the command and the output) or BY-INSPECTION. No fixes need proposing.
- Per claim: falsified, stands (executed), or stands (read only), in one or two lines.
- Spec deviations: reported in the item or the claims above, or SILENT.
- A `## Style` section per the style lane's page. A long tail is expected.
- The rubric, each rated 1 to 5 with one line of evidence: idiom and structure; test quality; doc and comment honesty.
- What you executed, with counts, and what you only read.

Then send me (the session that created yours) at most 50 lines: the branch, the sha, the verdict, the MAJORs in one line each, and the counts. Then stop and wait; a read of the fix pass may follow.
