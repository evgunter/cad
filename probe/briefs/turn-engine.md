# The unit: one engine answers what turned at a node

You are the IMPLEMENTER of
`work/boxfinish/two-engines-name-what-turned-at-a-node-and-disagree-on-a-turned-check.md`
(P1, cost M; review tier: single FULL review). Read the row first; it
is the specification. Then `docs/ERROR-DESIGN.md` E6 (what a leaf's
certificate compares, and what a flip names), the doc comments of
`drive.rs`'s `difference`, `turn_at` and `FlipEvidence`,
`resolve::first_difference`, `resolve::first_turn`,
`resolve/vdiff.rs`'s `diff_verdicts` and `path_in`, and
`crates/editor-core/tests/the_lanes_record_alike_at_the_nominal_interval.rs`.
PR 8455 (the parted gate, merged at `d455d5381b`) is the ground you
stand on: since it, a refusal carries its record (`record_in`), and
the drive's failure arm settles only a node the certifying vector
holds.

**Base.** Cut `boxfinish/turn-engine` from `origin/main`.

Binding, by path: `docs/prompts/implementer-discipline.md` (in full),
`CLAUDE.md`. Foreground rule, both halves: never arm waiters or
background chains for your own builds or tests, and launch any job that
would outlive a 600 s foreground call `setsid`-detached to a log,
record its PID and poll it in the foreground; never end a turn with a
job running, and a hosted CI wait is the same case. Your own
`CARGO_TARGET_DIR` outside the checkout
(`/home/user/turn-engine-target`), `CARGO_INCREMENTAL=0`, scratch
under `/home/user/turn-engine-scratch/`. No Co-Authored-By trailer,
no model names anywhere. Push after every coherent commit.

## What the final state has to be

- "What turned at this node, between two runs" has ONE answer in the
  tree, computed in one place. The drive's evidence (`FlipEvidence`),
  the resolver's `FlipSet`, `NodeVerdictDelta` and
  `Diagnosis::PredicateFlip`, and the lane-parity test all read it.
  For one pair of runs they cannot name different decisions.
- A consumer that needs less than the whole answer takes a view of it
  (the choices alone, say), named as a view, not a second walk.
- A failed node has an answer where its record exists. `path_in` holds
  no record for a failed node; say whether that is still needed now
  that a refusal carries one.
- The parity test finds its first difference through the same engine,
  marks included or excluded by a stated reason.

## An opening note first (under 40 lines), then carry on

1. **What a turn is.** One sentence each for: a choice answered with
   the other sign; a check answered with the other sign; a candidate
   read that differs; one record ending where the other goes on; a
   failed node. For each, which of the three readings names it today
   and what the one engine names it.
2. **Is each narrower reading needed?** For `diff_verdicts`' choices-only
   walk and the parity test's verdicts-without-marks: what breaks if it
   reads the whole record instead. "It has callers" is not an answer.
3. **The same-named skip** (the last paragraph of
   `work/boxfinish/the-two-lanes-decision-logs-differ-at-one-point-with-the-build-the-same.md`):
   where one run logs `[p+, p−, …]` and the other `[p−, …]`, the first
   difference reads as a flip of `p`. Can the engine tell a skip from a
   turn from what the records hold today? If not, say what it would
   need; do not build it without my answer.
4. **What moves.** Over editor-core's suites: how many resolver
   diagnoses, flip sets or drive verdicts change under the one engine,
   by kind. Zero is an answer.
5. If more than one final state is defensible (what the engine names
   for a turned check, say), lay them out as final states and stop
   there: that is a design question and I take it to designers. Do not
   pick one to keep moving.
6. Your plan in five lines.

## Rows the unit owes (name the mutant each is red under)

- One pair of runs whose records agree in every choice and turn one
  check: the drive's evidence and the resolver's diagnosis name the
  same decision.
- A node that failed after a turned decision: the same.
- The parity test goes red when the engine's reading changes (it reads
  the engine, not a copy).
- No second walk survives: a grep-shaped receipt in the PR body of
  every caller of `first_difference` and `first_turn`, and of every
  place that compares two records or two verdict vectors by hand
  (say what the pattern could not match, and look there).

Run, and say what ran: editor-core's fast set, the slow tests your
diff names (the parity test is in the slow set), the 1e-12 and 1e-6
rows of editor-core, `demos/tour` and `demos/wild` clippy if a public
signature changed. Run
`python3 scripts/work.py territory --base origin/main` and name any
coupled program in the report (`resolve/` is DOCTAIL's, `drive.rs` is
shared with CERTREAD, the parity test with CIW and GREEN). A second
lane (`boxfinish/lane-partings`) traces why the lanes log differently
and edits that test's pinned pairs; you own how the test reads a
difference, it owns the pins. What you find outside the unit is filed
(§6).

## Report

The opening note; then ONE report when the branch is whole and its PR
is open against main with the hosted gate concluded: head sha, the
change in five lines, item 4's counts re-taken on the final head, rows
and mutants, the sentences made true or deleted (quoted), what ran and
what did not, deviations, rows filed. First line of every message:
your estimate of the time left.
