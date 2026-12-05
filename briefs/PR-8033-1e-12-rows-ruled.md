# PR 8033: which `spline_section_trims` rows run at ε 1e-12 — ruled (TESSLANE orchestrator, 2026-12-05)

Rides the same ONE push as `PR-8033-merge-main-again.md`.

**The cost, from your table.** At ε 1e-12 the seven rows are 171, 461,
548, 607, 849, 1,482 and 1,543 s: 94 minutes run one at a time, 47 or
more two at a time, on every PR that edits `spline_section_trims.rs`
(this one, on every push) and in the nightly, whose three 1e-12 shards
already take 53, 95 and over 120 minutes (the third is cancelled at its
cap and then reports nothing for any row it holds). The per-PR bar is 15
minutes. Three quarters of each row's time is its own checks.

**Ruling.** At ε 1e-12:
- THREE rows run in full: the turned ball (171 s; the loop round the
  pole axis), the ball centred outside the wall (461 s), the cone against
  a ball on its flank (548 s). About 20 minutes one at a time, 10 in
  pairs, one row per carrier pose family.
- The other FOUR (ball inside the wall, rod round the pole, rod by the
  pole, cone against the tilted rod) stop at the top with
  `test_utils::loud_skip_marker!`, whose text gives the measured time and
  the date each last passed at 1e-12 (your run on the final code). They
  run in full at 1e-9 and 1e-6 as now.
- No new knob. If a dial that already exists fits (the shared effort
  dial, if the nightly raises it), use it and say which; otherwise the
  skip is on ε alone and the row below says the one-line edit that runs
  them.
- File a row (P3, cost M, tesslane): "four section-trim rows are not run
  at ε 1e-12: their checks cost 7 to 19 minutes each", with the table,
  what the checks are (winding, enclosed volume, sampled distance) and
  the two ways out (a cheaper check at tight ε; the booleans' own cost,
  which is `sectarms`' row). This is a deviation that owes a schedule;
  the row is it.
- `.config/nextest.toml`'s comment and the PR body say the same thing in
  one sentence each. The `section-trims` group stays (two of the three
  kept rows peak over 6 GB).

Reason, for the log: tests are tools; a row that passes once at 1e-12 and
then costs 25 minutes on every push and pushes a nightly shard past its
cap takes coverage away from every other row on that shard. The three
kept rows still read the feature at the tight ε on each carrier. This is
my judgement and the addendum review is asked to attack it.

After the push, read how long the hosted 1e-12 job took and put the
number in your one-line report.
