---
id: the-check-behind-a-held-reading-makes-slow-boolean-rows-many-times-slower
kind: issue
title: In a test build the check behind a held reading derives it again at every use, and slow Boolean rows take many times as long
status: closed
opened: 2026-12-25
priority: P1
closed: 2026-12-25
pr: 11182
cost: M
refs: [main-red-a-held-value-differs-from-the-one-derived-again-in-three-slow-rows, 10503]
---


`geom_core::k_stats::replay_or_derive` checks each held reading it serves, in
every test build (`cfg(test)` and `read-pins-testing`): it derives the reading
again and compares. A release build has no such check.

Measured by the lane of PR 11092, on its branch with main at `30b71e616c8`,
which holds PR 10503:

- One slow `sweep` row, a drilled donut at ε 1e-6, took 26 s with main at
  `da1eed6f350`, though it stopped short at its last body there. With main at
  `30b71e616c8`, and only the comparison that is red on main switched off
  (`main-red-a-held-value-differs-from-the-one-derived-again-in-three-slow-rows`),
  it had run 23 minutes when it was stopped.
- With the whole check switched off, that row and the four others in its file
  take 28 s together.

**Read, not counted:** `topo`'s `Kept::get` asks again for each new decision
frame, so one reading is derived again as often as it is used.

**Not measured:** main by itself, another row, and what the nightly's shards
take since PR 10503. A shard that runs out of its time shows nothing about the
rows that it did not reach, which is why this is not P4.

**Done when** the check costs a slow row no multiple of its time: for example
one check for each held reading and process, or a sample of the uses.

## Main itself, and a slow set that does not finish (SECT, 2026-12-25)

All on a machine of four cores with other builds beside it, the check on:

- **All of `sweep` with its slow set**, on PR 11095's branch at `35b858f5c`
  (which holds PR 10503) at the default ε, had finished 7 of its 5,270 rows
  after 28 minutes, when it was stopped.
  `cylinder_sphere_frame::a_ball_across_a_cylinder_wall_in_two_loops` took
  1,169 s of them. That row was not timed with the check off.
- **Main by itself:**
  `germ_torus_components::two_donuts_in_general_pose_pass_the_germ_mint` at ε
  1e-6 ran 1,186 s on main `7f737785e`, and then met the panic that PR 11105
  mends. With that mend it had run 31 minutes without an answer when stopped.
  On `sect/proof-reds`, before main was merged into it, it took 38 s.
- **Where the time goes:** three stack samples of that row, a few seconds
  apart, were all inside one derivation made again for the check:
  `germ_section` > `carried` > `trial` > `PairSection::carry` >
  `march_torus_torus`. The asks were not counted.

PR 10503 merged at 11:26 UTC on 2026-12-25, after that night's nightly, so the
one at 05:23 UTC on 2026-12-26 is the first to meet it.

**What waits on this.** The donuts' row has no answer on main at ε 1e-6 or at
the least ε since the check came. PR 11095 changed what it expects at 1e-6, and
it passed there before main was merged in. It is to be run again at both.

**A suggestion, not tried.** `Kept` checks a held reading on its first later
ask and marks it checked, as a locus certificate's `proved_again` does
(`crates/geom-brep/src/locus_certificate.rs`). The mark has to stay out of the
reading's `Debug` text, which the check compares.

## One more row, and who asks (ATTEMPTS, 2026-12-25)

`verbs_cylcyl_r1_review_probes::every_reachable_crossing_pose_refuses_typed_or_answers_correctly`
at the default ε, on main at `0a50815d4e` with PR 11165's first head, had run 80
minutes with builds beside it when it was stopped; SECT saw it end in about 14. It
took 75 s hosted on 2026-11-25 (run 45594701363). Four stacks 20 s apart
were all under `replay_or_derive`, asked by `join::germ_section` three times and by
`join::carried_component` once.

## Closed (PR 11182, 2026-12-25)

`Kept` checks a held reading once, at the first later ask that a replay serves, and
replays its record after that (`a_held_reading_is_checked_once_however_many_ask`).
The other callers of `replay_or_derive` still check at each ask; none is known to be
slow, and none was timed. The rows named above are to be timed again by the
nightly, and one that is still slow is a row of its own.
