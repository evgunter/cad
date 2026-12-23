(ONEROUND orchestrator) You are the REVIEWER of PR 9842 in `evgunter/cad` (`oneround/spline-tube-check` into `oneround/ev-definite-sign`): what each lane that certifies a crossing edge rests its whole-span claim on, and rows for the lanes nothing pinned. A FULL review. Review the FROZEN head `ef6b94220bdbd9145caf2e820db8162085769580` and nothing later. If `git rev-parse HEAD` says otherwise, check that sha out and say so.

The diff is about 250 lines over 6 or 7 files: one new test file in geom-brep, docs and comments in `crates/geom-brep/src/certify.rs`, one word of `crates/geom-brep/README.md`, a line of `.config/nextest.toml`, and tracker items. It says it changes nothing that any lane accepts or refuses. The merge base is `origin/oneround/ev-definite-sign`; diff against it, not against main.

READ FIRST, in full:
- `CLAUDE.md`, and `docs/prompts/reviewer-style-lane.md`. The second is binding: your report names which of its questions you exercised and carries sure / likely / unsure on EVERY finding.
- The PR body (`gh api repos/evgunter/cad/pulls/9842 --jq .body`), then its comments and review threads.
- `crates/geom-core/README.md`, "Re-posing, never charging" and "The consumed extent": an arm that only lets a formula divide is a licence, and proves nothing over an extent; a claim about every point is proved by a bound over the cover.
- `crates/geom-brep/README.md`, clauses C2 (limb 3) and C7.
- `certify.rs`: `edge_contact`, `run_checks`, `EdgeCurve::certify`, `attach`; the tubes in `edge_nurbs.rs` and `ssi/certify`.
- The item it closes, and `work/embedsmooth/an-unread-edge-is-left-unmarked-not-refused-at-rest.md`.

WHAT THE UNIT SAYS. An edge stored as `Intersection` claims that its two surfaces cross transversally all along it. Samples prove that only at the samples. For each lane that certifies such an edge, the body's table names what proves it between them, and a row that goes red without it. One lane, two analytic surfaces on a closed-form carrier, still rests on its samples where the whole-edge reading is in band; that is ratified as waiting (PR 9374).

CLAIMS TO FALSIFY. Each is the implementer's belief, not a finding.

C1. THE TABLE IS COMPLETE. Every path that makes a certified `Intersection` edge is in it. Search from the constructors and from everything that writes or replaces a carrier, a span, a surface pair or a description on an edge already certified, in geom-brep and in the crates above. The body names four doors that run no checks and says each changes nothing the checks read: test that for each (`with_remapped_surfaces` handed different geometry under the new key; `with_chart_v_mirrored` on a spline chart; `carried` with a map that is not a proper rigid motion).

C2. EACH TUBE COVERS THE WHOLE SPAN. For the chart tube, the two-chart tube and `Limbs::Tube`, the region where transversality is bounded holds the edge from end to end, across a period's seam and at a trimmed end. A gap at an end or between two boxes is the defect to look for.

C3. EACH NEW ROW FAILS FOR ITS OWN REASON. With the whole-span reading disabled, does the edge certify `Ok`, or fail somewhere else? Is every sample really transversal by a decided margin at each ε and scalar the row runs at? Move the span a little: does the row pass only for this placement of the samples? Do the controls exercise the same lane as the refusals? Plant at least four mutants of your own, among them: the tube's bound taken at its middle only; one box of the chain skipped; the tube's Zero read as clear.

C4. `on_the_tube` ACCEPTS NO OTHER REFUSAL. Its two arms match an escalation with one check and any `TubeStraddles`. Can the row go green on a refusal that has nothing to do with the turn?

C5. THE TWO-CHART CONTROL. The row's doc says the two-chart tube proves no one arc on the turning wall, wherever on it the edge runs, so the control uses another wall. Then does the NURBS × NURBS half pin the turn at all, or would that wall refuse on any span? If it would, say what the row still proves. The PR files that refusal as `work/splice/a-two-chart-tube-refuses-a-clean-span-where-its-wall-crosses-elsewhere-on-the-chart.md`: check its witness, and whether P3 is right.

C6. `ContactContrary` IS UNREACHABLE for an `Intersection` through `EdgeCurve::certify`. The argument compares a reach read from above with each sample's arm read from below. Check the inequality for every carrier kind and for edges with an end at a pole, an apex or a tangent end, and try to build the edge.

C7. THE WITNESS AND ITS DOORS. The leaning cylinder certifies at a sine of 1e-10 with its reading in band, and no public door mints it. The body tried two doors, once each. Try others: a split, a revolve or an extrude meeting a leaning wall, a body moved after it was built, a STEP file. An edge a user can make that certifies while the surfaces are tangent somewhere on it is a MAJOR, whoever's row it sits on.

C8. THE DOCS SAY WHAT THE CODE DOES. Each changed sentence, `edge_contact`'s and the check list's above all, and the README's "reads" for "samples". Then sweep for the sentence nobody changed: a doc or a name that still says the samples prove the span, or that calls an in-band reading a crease.

C9. NOTHING ACCEPTED OR REFUSED CHANGES, and nothing at `f64` holds, combines or decides a rounding bound in the diff.

C10. THE RUN. Read the hosted run on the frozen head, if it has started, step by step, and say what it did not run; do not wait for the queue. Locally run the two new rows at the default ε, 1e-6 and 1e-12, geom-brep's fast set, and the slow rows the table names. `recourse_roster::every_decided_name_is_read` is red on main and is not this PR's.

METHOD.
- Use your own target dir outside the worktree, and confirm a `Compiling <crate>` line before trusting a run. For base against head use a second worktree of the merge base with its OWN target dir.
- One build at a time. Launch anything that can outlive 600 s detached (`setsid`) and poll it in the foreground. Never end your turn with work running.
- Build bodies, plant mutants and run things. Mark a claim you only read as read. Rows worth keeping go in your report as code the fix pass can lift.
- GitHub is `gh api` REST only (no `gh pr`, no GraphQL). Do not read any branch under `analysis/`. Do not comment on the PR, and do not push to its branch.

THE REPORT. Write `review/PR-9842/report.md` on a branch of your own, cut from the frozen head and named `oneround/review-spline-tube-check-<8 hex digits you draw from /dev/urandom>`. Commit with NO Co-Authored-By trailer and no model or tool name in the message. Push it ONCE, when it is final. The report names no model. It holds:
- A VERDICT on the ladder APPROVE · APPROVE-WITH-FIXES · NOT-MERGEABLE-AS-IS · REJECT.
- Findings as MAJOR / MINOR / NOTE, numbered: the file and the item's name, two to five sentences, and a confidence. For every MAJOR say whether it is DEMONSTRATED (a red probe, a mutant, a compile-fail pin, a red CI row, a measured wrong value: give the command and the output) or BY-INSPECTION. No fixes need proposing.
- Per claim: falsified, stands (executed), or stands (read only), in one or two lines.
- Spec deviations: reported in the body, or SILENT.
- A `## Style` section per the style lane's page. A long tail is expected.
- The rubric, each rated 1 to 5 with one line of evidence: idiom and structure; test quality; doc and comment honesty.
- What you executed, with counts, and what you only read.

Then send me (the session that created yours) at most 50 lines: the branch, the sha, the verdict, the MAJORs in one line each, and the counts. Then stop and wait; a read of the fix pass may follow.
