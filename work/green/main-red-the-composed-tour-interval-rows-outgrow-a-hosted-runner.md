---
id: main-red-the-composed-tour-interval-rows-outgrow-a-hosted-runner
kind: issue
title: Main red (nightlies 12-21 and 12-22): the composed tour's two interval rows and the fillet spine-token pair grow several times over, to 27 GB, and take the nightly's runners with them
status: closed
opened: 2026-12-23
closed: 2026-12-23
priority: P1
cost: M
---

Found by VIGIL's `vigil/nightly-1e-12` lane, reading why the nightly's
full-suite legs lose their runner
(`work/vigil/the-nightlys-1e-12-legs-lose-their-runner-mid-suite.md`).
They are in no other row, because most legs that hold them left no report.

## Measured

- `editor-core::all the_lanes_record_alike_at_the_nominal_interval::die_composed_tour`
- `editor-core::all a_zero_width_replay_of_the_slowest_witnesses_records_alike_interval::die_composed_tour`
- `editor-core::all a_fillets_spine_token_reads_alike_at_every_scalar::a_fillet_whose_spine_has_rounding_width_builds_at_every_scalar_at_the_nominal`
- `editor-core::all a_fillets_spine_token_reads_alike_at_every_scalar::a_fillet_over_a_box_on_its_radius_passes_the_mint_at_the_pair`

The first two (`lanes` and `zero-width`):

| | 12-19 | 12-20 | 12-21 | 12-22 |
|---|---|---|---|---|
| lanes, default | 492 s | 433 s | killed at 1,800 s | leg lost |
| lanes, 1e-6 | 527 s | 494 s | leg lost | leg lost |
| lanes, 1e-12 | 424 s | 402 s | leg lost, in flight at 780 s | leg lost |
| zero-width, default | | 638 s | leg lost, in flight | leg lost |
| zero-width, 1e-6 | | 963 s | leg lost | leg lost |
| zero-width, 1e-12 | | 955 s | killed at 1,800 s | killed at 1,800 s |

The process held 4.5 to 5.8 GB on 12-19 and 12-20. On 12-21 and 12-22 it
grows by about 1 GB a minute, to 14 GB resident with 13 GB of swap in use
when the 30-minute end takes it, and has not finished.

The spine-token pair took 170 to 420 s at about 1 GB each on 12-19 and
12-20. On 12-21 the first was still running at 1,380 s at 1e-12 with over
10 GB, and both were at 555 and 579 s at the default eps, with 6 GB in the
larger, when their legs were lost. At 1e-12 the second fails on every night
(an assertion), at up to 5.8 GB since 12-21.

So the turn is between main `3cee88e99a` (12-20) and `206ab86912` (12-21).
Not bisected. The first merge to try is PR 9514's (`cee484d9fd`), which is in
that range. GREEN's PR 9828 bisects the contradiction instrument's
corpus row (seconds to half an hour over the same night) to it, on the
symbolic forms of its new crossing margins. The BOXFINISH merges in the
range that move the interval drive are PRs 9610, 9104, 9641, 9657, 9696
and 9653.

`sym11_exact_channel_rows::sym11_the_exact_channel_never_contradicts_past_the_ceiling`
at 1e-12 turned the same night: 7 s on 12-20, still running at 867 s on
12-21 when its leg was lost. It asks the contradiction instrument too.

## Done when

Each row finishes in minutes and in single gigabytes again. If the cause is
PR 9514's, close this on the row that fixes it, after timing these four.

Reproduce, with an eye on the process's memory:
`cargo nextest run -p editor-core --ignore-default-filter -E 'test(=the_lanes_record_alike_at_the_nominal_interval::die_composed_tour)'`.

## Closed (GREEN, lane D, PR 9977, 2026-12-23): every row is held

Bisected by local builds to PR 9514's merge: each of the five finishes at its first parent `48ce8e0285` and runs away at the merge `cee484d9fd`.

- The four memory rows are held by EMBEDSMOOTH's `work/embedsmooth/a-touch-asked-of-the-symbolic-tier-per-piece-grows-a-fillets-build-past-ten-gigabytes.md` (P1), which has their times and memory at both heads and closes on timing them.
- `sym11_the_exact_channel_never_contradicts_past_the_ceiling` at 1e-12 is held by EMBEDSMOOTH's `work/embedsmooth/the-contact-readers-crossing-margins-take-the-contradiction-instrument-from-seconds-to-half-an-hour.md` (P1): 11 s before, unfinished at 600 s since.

None is pinned or ignored, so the nightly's legs that hold them stay at risk until the first of these is fixed. The open PR 9707 does not fix either.
