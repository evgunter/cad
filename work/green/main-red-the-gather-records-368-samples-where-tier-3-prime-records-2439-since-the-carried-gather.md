---
id: main-red-the-gather-records-368-samples-where-tier-3-prime-records-2439-since-the-carried-gather
kind: issue
title: main red (probe): assemble_one_local_battery's gather records 368 samples and tier 3′ 2439 at 4521566e0a, after the carried gather (PR 7723)
status: closed
opened: 2026-12-13
priority: P2
cost: C
closed: 2026-12-13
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

## Closed (2026-12-13): the row's premise, re-cut by PR 9124

The red was the row's premise, not the carry. The gather's 368 samples are exactly tier 3′'s census (60 + 188 + 120). The 2,071 it no longer records are the member's own tier 3, bit for bit what a standalone `topo::finish` of the member records, and all of them are on the evaluation's log. PR 9124 (main `14ce0ea1c14`) re-cut the row to assert that split (`the_census_at_the_gather_and_the_members_own_tier_3_pay_tier_3_prime_once`), and forcing `Arrivals::carries` false reds it.
