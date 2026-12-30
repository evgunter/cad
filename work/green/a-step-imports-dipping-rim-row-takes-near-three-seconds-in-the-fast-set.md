---
id: a-step-imports-dipping-rim-row-takes-near-three-seconds-in-the-fast-set
kind: issue
title: Main red (closure): step-import's a_rim_below_its_corner_is_refused_with_what_the_census_asks_for takes 2.7 s against the one-second bar
status: closed
opened: 2026-12-26
closed: 2026-12-26
---

`crates/step-import/tests/a_rim_on_uneven_weights_that_dips_is_never_sound.rs`,
`a_rim_below_its_corner_is_refused_with_what_the_census_asks_for`, passes and takes 2.732 s alone on a
runner at the median speed (3.718 s beside the others), against the one-second bar for the fast set. The
closure run of PR 11280 is red for it (job 160399056519, 2026-12-26), and so is any other that runs
`step-import` in the closure. The row came to main with 36bb5619aed, 2026-12-25.

**Done** when the row is under the bar, or stands in the slow set with its time.

## Closed (2026-12-26): in the slow set since PRs 11317 and 11320

BORDERS' PR 11317 (`f2bd78c4f5a`) and GREEN's PR 11320 (`9aeb0afc8ea`, lane
C, round 9) each put
`a_rim_on_uneven_weights_that_dips_is_never_sound::a_rim_below_its_corner_is_refused_with_what_the_census_asks_for`
in `step-import`'s slow set with a hosted time (2.53 s and 2.435 s in
`.config/nextest.toml`), so the closure's fast set no longer runs it. The
filter now names it twice, which changes nothing. Checked on main
`dc7e37f3b0d` (GREEN, lane A, round 11).
