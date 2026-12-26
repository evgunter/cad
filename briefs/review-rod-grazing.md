(ONEROUND orchestrator) You review one finished unit: a slow row that PR 9607 turned red at ε 1e-6, a rod that grazes a lofted barrel, and its cure. Review the FROZEN head `d0c42a43ff7f52d9dd02c81e6b302ebe66b11a17` (`oneround/rod-grazing-a-barrel`, PR 11605) and nothing later. Its base is `ae439362674a197466113dc90d7fc18ebfe7a2e4`. This is the unit's only review: a FULL one, claims and style.

READ FIRST, in full: `docs/prompts/reviewer-style-lane.md`, `docs/prompts/ci-and-merging.md`, the PR's body (`gh api repos/evgunter/cad/pulls/11605 --jq .body`) and `git diff ae43936267 d0c42a43ff`. As context: `[failure]` in `docs/DESIGN.md` ("a cap decides whether there is an answer, never which"), and the row that the unit closes under `work/oneround/`.

THE CHANGE. The curve in which two surfaces meet is traced from a start that a Newton iteration settles. The settle stopped once the start stood near enough to both surfaces. Where they cross at a shallow angle, that start can lie far along them from the true curve. Now it also asks how long its next correction would be, in metres. Its count goes from 8 to 64. And where a chord is joined to a closed section, a site is at the section's own start by its foot on the curve, and no longer by the point itself.

CLAIMS TO FALSIFY. Each is the implementer's belief, not a finding.

C1. **THE SETTLE'S PLACE IS READ RIGHT.** The next correction's length bounds how far the state stands from the curve, to first order, in metres for every system that settles (`coordinate_scale`, charts whose coordinate is an angle, a pole or an apex where a scale is zero, a spline whose speed varies). Where is it short while the state is far away, or long while it is on the curve?
C2. **NOTHING THAT SETTLED BEFORE IS LOST.** A state that main keeps is still kept, and lies no further from the curve. Look at a tangency, at a curve that ends on a domain's edge, at a start where the matrix loses rank, at a settle whose residual reaches the target and then rises, and at one that spends all 64. Which branch does each stop end, and does any reader of `SettleStop` (`Target`, `Stall`, `Cap`) act differently now?
C3. **64 IS A BOUND AND NO RULE.** The doc's numbers (31 corrections, a ratio of about ten, 54 and 75) are right, and no answer depends on the count, as DESIGN asks. Does a settle that used to end on 8 now run on to another branch of the curve, or to another solution?
C4. **THE SEAT BY THE FOOT.** `at_seat` now reads the parameter that `place` gives, times the speed at the seat. `place` now runs BEFORE the seat is asked, for both ends. Does a chord that main joined now refuse because `place` escalates at a seat? What of a closed section with a node at its seat, where `place` answers with an arc's end? A site between the two readings, near the seat but not at it; a section whose speed at the seat is far from its speed beside it; a tiny loop, whose whole length is a few ε; a chord that is the whole loop.
C5. **A SITE OFF ITS FOOT IS STILL REFUSED WHERE IT SHOULD BE.** The new comment says that the certificate reads whether the point is within the band of the chord's end. Show that it does: a site well off the curve, whose foot is the seat, must not come out as a certified chord.
C6. **THE GRAZE'S ANSWERS ARE RIGHT**, and not only answers: the volumes of union, intersection and difference add up, and the section lies on both walls, at the depths and the ε in the body's table. Then grazes of your own: other depths between 3 ε and 1e4 ε, a rod turned, moved off centre and scaled, at 1e-6, 1e-9 and 1.37e-12, base against head. A body that the base builds and the head refuses is a finding, and so is one that the head builds wrong.
C7. **THE ROW'S WIDENED ARM IS NO WIDER THAN THE KERNEL.** It accepts one `VolumeSignUnresolved` for the intersection at the thin depth at any ε, where the intersection builds at 1e-6 today.
C8. **THE TWO THINGS LEFT OUT ARE RIGHTLY LEFT OUT**: the bracketed settle on a side's root, which still targets its residual alone, and the settle beside a touch of unlike curvatures (`work/ssi/a-settle-beside-a-touch-of-unlike-curvatures-zigzags-past-any-count.md`). Can the first make the same defect at a side's root?

WHAT THE IMPLEMENTER RUNS, so that you need not repeat it: on the merged head, geom-brep's and topo's fast sets and the lofted-wall module at the three ε (running now, I send you the result); before the merge, `sweep`'s slow set at 1e-6 and 1e-9, whose 75 failures all fail on the base too. NOT run by anyone: `sweep`'s slow set at 1.37e-12.

METHOD.
- **You share this machine** (4 cores, 15 GB) with other agents that build. Make your own clone with `local-scripts/new-lane.sh` under `~/.local/share/cad-work/`, or a worktree there, detached at the frozen head, with your OWN target directory outside every checkout; the same again for the base. Never touch `/home/user/cad` itself, nor another agent's directory. Every cargo command takes a slot: `local-scripts/with-build-slot.sh`. One large compile at a time, and expect to wait for the slot: read, and write your probes, meanwhile.
- Confirm a `Compiling <crate>` line before you trust a run. Launch anything that can outlive 600 s with `setsid`, its output in a file, and poll it in the foreground. Never end your turn with work running.
- Spend your runs on probes of your own, base against head, and on what looks wrong. `scripts/run-gates.sh` and the implementer's own list are not yours to repeat.
- Plant at least: the place asked in chart units and not in metres; the seat asked by the point again; the count back at 8; the settle handing back its last state.
- Never build with `--all-features` for a slow run. Set `CARGO_INCREMENTAL=0` and `CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0` to save disk.
- Mark a claim you only read as read. Rows worth keeping go in your report as code that the fix pass can lift.
- GitHub is `gh api` REST only. Do not read any branch under `analysis/`. Do not push to the unit's branch, open no PR, and dispatch nothing.

THE REPORT. Write `review/rod-grazing/report.md` on a branch of your own, cut from the frozen head and named `oneround/review-rod-grazing-<8 hex digits you draw from /dev/urandom>`. Commit with NO Co-Authored-By trailer and no model or tool name in the message. Push it once, when it is final. The report names no model. It holds:
- A VERDICT on the ladder APPROVE · APPROVE-WITH-FIXES · NOT-MERGEABLE-AS-IS · REJECT.
- Findings as MAJOR / MINOR / NOTE, numbered: the file and the item's name, two to five sentences, and a confidence. For every MAJOR say whether it is DEMONSTRATED (give the command and the output) or BY-INSPECTION. No fixes need proposing.
- Per claim: falsified, stands (executed), or stands (read only), in one or two lines.
- Deviations from the row: reported, or SILENT.
- A `## Style` section per the style lane's page. A long tail is expected.
- What you executed, with counts, and what you only read.

When it is pushed, delete your build directories. Your last message is at most 50 lines: the branch, the sha, the verdict, the MAJORs in one line each, and the counts.
