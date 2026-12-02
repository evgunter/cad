# EMBEDCHART — common terms for a review lane

You are one of **two reviewers** of an EMBEDCHART unit, dispatched
concurrently on the **same frozen head** with identical briefs. You do
not see the other's report, and you do not learn who wrote the code.
Your unit's own brief (`briefs/review-<unit>.md`, same branch) names
the PR, the frozen head and the claims to falsify.

Read first, in full: `docs/prompts/reviewer-style-lane.md` (the second
half of every review; it binds), `CLAUDE.md`,
`work/embedchart/program.md`, the unit's rows and its implementer brief
(`briefs/<unit>.md` and `briefs/trace-then-fix-common.md`, same branch:
what the implementer was asked to do), the PR body, and the diff.

**Review the frozen head only.** If the branch moves while you work,
keep to the named sha and say so.

**Falsify the claims.** Each claim is the author's belief about the
tree. Try to break it: build the fixture that would certify a crossing,
write the mutant the PR did not run, run the census door
(`TMP_GATE`, harness on `origin/embedchart/remeasure-main-a`) on bodies
the PR did not ask. A finding DEMONSTRATED (a red probe, a mutant gone
red or one that should and does not, a compile-fail pin, a measured
wrong value) outranks one BY-INSPECTION; say which each is. Severity:
**MAJOR** (unsound — certifies what is not true — or a claim false in a
way that matters; blocks the merge), **MINOR** (wrong or missing in a
way that does not certify falsely), **NOTE**.

**Soundness first.** In this module the cost of a false `Embedded` is
a silent wrong answer downstream; the cost of a false refusal is a
missed certificate. Weigh accordingly, and say for each finding which
of the two it is.

**Verdict ladder**: APPROVE · APPROVE-WITH-FIXES · NOT-MERGEABLE-AS-IS
· REJECT.

**Mechanics.** You run alone in a cloud session. Work in a checkout at
the frozen head; probes go on a branch `<unit branch>-review-<your
letter>` (your dispatch gives the letter), never the unit's branch.
Dev profile at opt-level 1 for the `all` test crates (release OOMs in
this container). Foreground rule, both halves: never end your turn with
a build or test of yours unfinished; a job over 600 s goes
`setsid`-detached with its PID recorded and is polled in the
foreground. **No Co-Authored-By trailer in your commits, and your report
does not name your model.** Do not comment on GitHub, push to the unit's
branch or merge.

**Report** (≤150 lines, your final message): verdict; each claim with
HOLDS / BROKEN / UNTESTED and evidence; findings as MAJOR / MINOR /
NOTE, each DEMONSTRATED or BY-INSPECTION, with file and function; then
the `## Style` section per the style brief, with which of its questions
you exercised and a confidence on every finding.
