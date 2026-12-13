# The unit: why the witness and the box lane log differently at one point

You are the IMPLEMENTER of
`work/boxfinish/the-two-lanes-decision-logs-differ-at-one-point-with-the-build-the-same.md`
(P1, cost M; review tier: single FULL review). Read the row in full
first; it is long because it holds four measurements, and its last
three sections are the current state. Then `docs/ERROR-DESIGN.md` E6
(a drive's witness and its replay on the zero-width box at the nominal
record alike) and
`crates/editor-core/tests/the_lanes_record_alike_at_the_nominal_interval.rs`,
which pins each corpus document's first difference today.

**Base.** Cut `boxfinish/lane-partings` from `origin/main`.

Binding, by path: `docs/prompts/implementer-discipline.md` (in full),
`CLAUDE.md`. Foreground rule, both halves: never arm waiters or
background chains for your own builds or tests, and launch any job that
would outlive a 600 s foreground call `setsid`-detached to a log,
record its PID and poll it in the foreground; never end a turn with a
job running, and a hosted CI wait is the same case. Your own
`CARGO_TARGET_DIR` outside the checkout
(`/home/user/lane-partings-target`), `CARGO_INCREMENTAL=0`, scratch
under `/home/user/lane-partings-scratch/`. No Co-Authored-By trailer,
no model names anywhere. Push after every coherent commit.

## What the final state has to be

Every corpus document records alike at the nominal, and the parity
test pins nothing: E6's sentence is true of the corpus. This unit goes
as far toward that as the causes allow, and leaves each pin that
remains with a row that names its cause and its owner.

## Step 1: trace every pinned parting to its cause, by running

The row's earlier traces were read, not run, and say so. Yours are
run. For each pair the parity test pins (the four pairs of the
corpus table, `vessel`'s, `path_sweeps`', and `cup`'s if it is still
listed), find the first place in source where the two lanes do
different work, and DEMONSTRATE it: a probe that makes the two lanes
agree at that place and shows the pin move, or a trace of both lanes'
calls to the point they part. A cause you could only read is reported
as read.

Sort each cause into what it is. The classes the row already names,
which are hypotheses until run:

- a pass one scalar runs alone, behind a scalar-keyed switch
  (`T::spins_by_frames()`, `T::WITNESS`, `ProfileLane::pass_one`, an
  `AtRestPolicy` lane that is `Some` at one scalar);
- two predicates deciding one fact (`curve_carrier_gap` against
  `curve_carrier_clear`);
- one lane skipping a same-named decision the other makes;
- a loop whose count of rounds outward rounding moves.

## An opening note (under 50 lines) when step 1 is done; then wait for my answer

A table: document, the pinned pair, the cause with its site by name,
DEMONSTRATED or read, its class, the program that owns the site
(`python3 scripts/work.py territory --files -`), and what you would do
about it stated as a final state (what both lanes log there, and why
that is what the decision means, not what makes the pin go away).
Mark each proposed repair as one you would build in this unit or one
that is its owner's, and price the whole (if it is more than a medium
unit, say so and say where you would cut it).

Do not start a repair before my answer: which lane's logging is right
at a site is a decision about what the record means, and some of
these are other programs' ground with rows of their own
(`limb-2-logs-other-decisions-at-an-enclosure-scalar-than-at-the-witness`
on ISOTAIL; `a-witness-records-curved-premise-checks-the-interval-replay-skips-so-no-curved-leaf-certifies`;
`a-lane-choice-is-logged-as-a-choice-so-a-turned-one-refuses-a-leaf-the-general-lane-serves`).
Where a row already covers a cause, add your evidence to it.

## Then: the repairs I answer with

Each repair removes its pin from the parity test in the same commit
and owes a row that goes red if the two lanes part there again (name
the mutant). No baseline is a target: a pin that moves to a later
difference is re-pinned to what is true and reported.

A second lane (`boxfinish/turn-engine`) is making the drive, the
resolver and that test read a difference through one engine. It owns
how the test reads; you own the pins. Merge its branch only if I tell
you to.

Run, and say what ran: the parity test (slow set) after every repair,
the fast sets of the crates you touch, their 1e-12 and 1e-6 rows,
`demos/tour` and `demos/wild` clippy if a public signature changed,
`python3 scripts/work.py territory --base origin/main`. What you find
outside the unit is filed (§6).

## Report

The opening note; then ONE report when the branch is whole and its PR
is open against main with the hosted gate concluded: head sha, the
table again with what was done per row, rows and mutants, what ran and
what did not, deviations, rows filed. First line of every message:
your estimate of the time left.
