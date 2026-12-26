# Review brief: SELFREF U1, PR 11480

Repository `evgunter/cad`. You review PR 11480 at the frozen head **eba1e819d4f9935f412ee6ec2db2866fb3b2d3f5**.
Diff against the merge base with `origin/repeat/start`: **275945ea50e5de25633a8baf21afadefebe6cc16**
(`git diff 275945ea50e5de25633a8baf21afadefebe6cc16 eba1e819d4f9935f412ee6ec2db2866fb3b2d3f5`). The PR is stacked on PR 11400; what 11400
changes is not under review. Later commits on the branch are not either.

This file is the whole brief. Another reviewer has the same one and works at the
same time. **Until your report is delivered, do not fetch, check out or read the
other review's branch, directory, or comments, and post nothing on the PR.** If
you glimpse any of it, say so in the report. Do not say in your report or in any
commit which model you are, and put no co-author trailer on commits. If you
learn or guess who implemented this, leave it out.

## Read first, in your own clone at the frozen head

- `CLAUDE.md`; `docs/prompts/reviewer-style-lane.md` in full (it is the second
  half of this review); `docs/prompts/ci-and-merging.md`;
  `memories/review-and-dependency-policy.md`; `memories/agent-lane-operations.md`.
- The design: `docs/DESIGN.md` `[variables]` and `[variables.poses]`,
  `docs/PATHS-DESIGN.md` §1b and its *Not yet* table,
  `crates/editor-core/VARIABLES.md` (VR1 to VR9) or wherever the companion table
  now puts it.
- The unit: `work/selfref/a-profile-point-argument-holds-one-point2-variable.md`,
  and in `work/selfref/a-profile-cannot-refer-to-its-own-earlier-parts.md` the
  "U1" scope and the ruled Q1 to Q15.
- The PR's body, from GitHub (`gh api repos/evgunter/cad/pulls/11480 --jq .body`).
  It is the author's account. Check it; do not lean on it.

## The unit in three sentences

A profile is a stored program of loops and steps. Each point argument of a step
used to hold two numbers, each a read of a `Length`; it now holds one read of a
`Point2` variable, whose written definition holds the two `Length`s. The only new
behaviour meant is that two steps may read one named point.

## Claims to falsify

These are what I believe, and not findings. Correcting one is a finding.

1. **No geometry moved.** Every body, volume and coordinate that existing
   documents evaluate to is unchanged, at `f64` and at `Interval`, at every ε row.
   Pinned digests moved only because ids did. The author compared dumps of what
   feeds the digests, ids struck out, and discloses exceptions: judge those, and
   judge whether striking ids out could hide a real change (an order, a swapped
   x and y, two points exchanged).
2. **Every point argument is one read.** No step, loop template, authored form,
   persisted form, Python or viewer path still holds, or quietly rebuilds, a pair
   of numbers in place of the point. Look for the one that was missed.
3. **A shared point is one value.** Two steps that read one named point move
   together under every edit door that can write it, and stay one point through
   save, load, copy, undo and redo, replay, and `SetProgram`. Nothing splits a
   shared point silently, and nothing merges two equal points.
4. **An unnamed point has one reader, at both doors.** A second reader of an
   anonymous point is refused with a typed error at the edit and at load, and so
   is each malformed shape: a wrong kind at the slot, a wrong-dimension number in
   the definition, a missing or dangling id, a cycle.
5. **The number listing.** `Doc::slots` lists a point as one operand slot and
   also lists a *written* point's two numbers under the reader's address, by one
   mechanism shared with `AxisLine` and derived, never stored. So:
   (a) nothing that walks `Doc::slots` counts a reader or a number twice: reader
   counts, release and garbage collection, ranges and probes, the display and
   solver's parameter lists, with a point read once, read twice, and read twice
   with one reader deleted;
   (b) a write at one reader's address moves every reader, and is reported so;
   (c) a point that is not written lists no numbers.
   Ruled Q6 says "a point argument is one slot; the coordinate `StepArg`s go, and
   the definition's own `Length`s are edited by id". The listing departs from its
   wording. Is it within its principle, and is it stated in the body?
6. **Coordinates of a point keep everything they had as step arguments**:
   expressions, units and notation, document variables, solver parameters,
   ranges, diagnostics that name the right step and argument, and names.
7. **Save, load and replay are identities**, for an anonymous and a shared
   point, and a file of the previous version is migrated or refused as the
   repository's own rule for persisted versions says.
8. **The tests can go red.** For the central ones (sharing, both refusals, the
   three counting conditions, round trips), plant the fault and see. Say which
   mutants survived.
9. **The later units fit on it.** Next come definitions that read an earlier
   piece's centre or vertex, a family of points read at an index key, and the
   same treatment for directions. Name anything here that they would have to undo.

## What to do

- **Use it.** Through the public API (Rust, and Python if it builds in
  reasonable time) write a few real profiles: a bore from two circles on one
  named point; a rounded outline whose corners share points with holes; a shared
  point driven by an expression. Edit, undo, save, load, re-evaluate, delete one
  reader. Report what the library was like to use, as well as what broke.
- **Run what only a reviewer would**: probes, planted faults, comparison with
  the base. Do not re-run whole existing suites. Check instead what the PR says
  ran, at which commit, and hosted CI for the head.
- Read all of the change under `crates/*/src`, and sample the tests and
  re-pinned values.
- Style lane, with most weight on Q1 (parallel roles: a second walk over slots,
  a second written-point form, helpers duplicated between editor-core, pncad,
  pncad-py and viewer), Q3 and Q4 (prose that still says a point is two slots).

## Your lane

- Clone: `/root/.local/share/cad-work/selfref-review-r1/cad` (already made, at the frozen
  head, detached). Target directory: `/home/user/selfref-review-r1-target`. Private scratch:
  `/tmp/claude-0/s/002318966344/scratchpad/selfref-review-r1/`. Use no other lane's
  directories, and do not look for them.
- The machine is shared (15 GB of memory). Run every heavy `cargo` command under
  `local-scripts/with-build-slot.sh`, one at a time, and build only the packages
  that you need. Your target may hold about 12 GB. Do not delete anything outside
  your own directories, and kill only PIDs that you started.
- Fetch by branch name, never all refs, and never rewrite history. Push probes
  worth keeping to `selfref/selfref-review-r1` (from the frozen head), and to no other
  branch. Commit no email address or personal identifier.
- Prefer the foreground for commands; a notice that a background job ended may
  not arrive.

## The report

Your final message, at most 200 lines, and nothing that names a model:

1. **Verdict**: APPROVE, APPROVE-WITH-FIXES, NOT-MERGEABLE-AS-IS or REJECT.
2. **MAJOR / MINOR / NOTE** findings, numbered. Each has `file` and function, what
   goes wrong with concrete input, a confidence (`sure`, `likely`, `unsure`), and
   DEMONSTRATED (say by what: red probe, mutant, compile failure, measured wrong
   value) or BY-INSPECTION.
3. Each claim above: held, falsified, or not settled, with how you checked.
4. Deviations from the spec: reported in the body, or silent.
5. **Rubric**, 1 to 5 with a line of evidence each: idiom and structure; test
   quality; honesty of docs and comments.
6. What using it showed.
7. `## Style`, as the style brief says, naming the questions that you exercised.
8. What you ran, and what you did not get to.
