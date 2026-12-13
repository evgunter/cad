---
id: main-red-the-gather-records-368-samples-where-tier-3-prime-records-2439-since-the-carried-gather
kind: issue
title: main red (probe): assemble_one_local_battery's gather records 368 samples and tier 3′ 2439 at 4521566e0a, after the carried gather (PR 7723)
status: open
opened: 2026-12-13
priority: P2
cost: C
---

Filed by BOXFINISH's plain-box lane (PR 8496), which found it red on
its merged head and then on main alone.

## What

`crates/editor-core/tests/assemble_one_local_battery.rs:87`,
`the_gather_pays_tier_3_prime_once_and_the_at_rest_check_nothing`
(`--features test-support,probe`; it evaluates at `Probe` with no
parameter box), red on main at `4521566e0a`, run alone in a worktree of
main at the CI profile:

    assertion `left == right` failed: the gather recorded 368 samples and tier 3′ 2439: the gather must pay tier 3′ once
      left: 368
     right: 2439

The row asserts that the product's gather records exactly the samples
`topo::validate_pseudomanifold` records on the same body. It was green
on PR 8496's head before that head merged main across PR 7723
(`67ba86287e`, the gather carries its finished members' verdicts,
`topo::Assembled::carries_its_arrivals`), which suggests the gather now
carries what it used to pay for (not read). Whether the row's premise ("the gather pays tier 3′
once") is now the wrong statement for a carrying gather, or the carry
skips a sample it should record, is the first thing to read. Not
bisected further. The hosted `test (kernel)` job was green on PR 8496's
head with it red locally, so the gate does not appear to run it
(it needs `probe`).

Closed predecessor of the same row:
`work/onehome/main-red-the-gather-records-one-sample-tier-3-prime-does-not.md`.
