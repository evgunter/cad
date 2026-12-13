# The unit: a ⊔ taken by a union parts at a box leaf on the census's question

You are the IMPLEMENTER of
`work/boxfinish/a-gather-under-a-union-parts-at-a-box-on-the-census-question-the-lanes-ask.md`
(P1, cost M; review tier: a single FULL review, since the repair
decides what both lanes of a drive put on the record at a taker, and a
wrong answer certifies a leaf that should not be or keeps every such
leaf uncertified). You found this row yourself, tracing for PR 7723;
read it again as it stands on main, then `docs/ERROR-DESIGN.md` E6 (a
drive's witness and its replay on the zero-width box at the nominal
record alike; "a reader that tries readings in turn owns its
attempts").

**Base.** Cut `boxfinish/gather-taker-census` from `origin/main` (it
holds PR 7723, PR 9099 the gather-records unit, PR 9124 your probe
row, and PR 8532: `Dual<T, const K>` now holds K tangent slots).

Binding, by path: `docs/prompts/implementer-discipline.md` (in full),
`CLAUDE.md`, `docs/DESIGN.md` `[unrepresentable]`, `[simple.checks]`
and `[failure.taxonomy]` (no plain `assert!` in non-test code).
Foreground rule, both halves: never arm waiters or background chains
for your own builds or tests, and launch any job that would outlive a
600 s foreground call `setsid`-detached to a log, record its PID and
poll it in the foreground; never end a turn with a job running, and a
hosted CI wait is the same case. Your own `CARGO_TARGET_DIR` outside
the checkout (`/home/user/gather-taker-target`), `CARGO_INCREMENTAL=0`,
scratch under `/home/user/gather-taker-scratch/`, never the shared
session scratchpad. No Co-Authored-By trailer, no model names
anywhere, no email addresses. Push after every coherent commit.

## What is known, and what is only read

- Measured (yours): at ±0.6 rad the leaf logs 653 entries against the
  witness's 293; at step 1 the witness holds `pm_census_ef_residual`
  (Choice) where the box leaf holds `curve_pair_span_end_chord`
  (Choice); at ±0.01 rad the root is refused `Parted` at node #89
  step 1.
- Read, not run (the lane-partings lane, whose eight repaired sites
  are not this): the 653 against 293 fits the `AtRestPolicy` split —
  at the box lane `take` finishes a clone live, while `f64` relogs the
  record it held at leaf time. Treat that as a hypothesis.
- Related and NOT this, per the row: the moved-⊔-leaf defect
  (`a-moved-gather-leaf-is-finished-again-at-f64-without-its-census-so-the-lanes-part-at-its-taker`).
  Say in your note whether the two share a site after all.

## Step 1: trace it to its site, by running

Find the first place in source where the two lanes do different work
at the taker for this document, and DEMONSTRATE it: a probe that makes
the lanes agree there and shows the parting move or go, or a trace of
both lanes' calls to the point they part. Then the measurement the row
owes: over the box-lane suites and the tour, the count of leaves that
part at a census `Choice` whose role or name differs between the
lanes, by document.

## An opening note (under 40 lines) when step 1 is done; then wait for my answer

The site by name and the program that owns it
(`python3 scripts/work.py territory --files -`); DEMONSTRATED or read;
the count; and the final states you see, each stated as what BOTH
lanes put on the record at a taker and why that is what the decision
means (not what makes the parting go away). The row names two shapes:
the two lanes ask the census the same questions at a taker, or the
route is not on the record. If the cause is that one lane re-derives
at the taker what the other carries, say what PR 7723's carry and PR
9099's records already make true there and what is left. Price it; if
it is more than a medium unit, say where you would cut it.

Do not start the repair before my answer: which lane's record is
right at a site is a decision about what the record means, and if the
answer changes what E6 says it goes to designers first.

## Tests that close the row

- The row's document, range-driven, certifies its leaves or refuses
  them for a reason that is true of the body; no `Parted` at the
  taker. Name the mutant that reds it.
- Whatever the count found, as rows or as pins with their owners'
  rows.
- The probe-gated modules of the crates you touch, run with
  `--features probe` before you report (PR 9124's lesson: the PR gate
  does not build `probe`).

## The report

ONE message to the orchestrator (`send_message` of the
claude-code-remote MCP server, `session_id:
session_013QoYWYDafoXFXBkoDoWM5w`), under 150 lines: the PR number and
head; the hosted run read at the STEP level; what both lanes now
record at a taker and the sentence at the site that says why; the
count before and after; rows and their mutants; the sweep with what
its pattern could not match and the second pass at that gap;
deviations, each marked better-than-the-letter or owing a row; rows
filed and where. Send an estimate of the time left as the first line
of every message.
