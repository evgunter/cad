---
id: the-upper-bound-band-row-costs-over-the-fast-sets-second
kind: issue
title: m10_5_clearance_interval::a_band_whose_upper_bound_answers_at_the_root_splits_as_its_lower_alone costs over the fast set's one second
status: open
opened: 2026-12-24
---


`editor-core` `m10_5_clearance_interval::a_band_whose_upper_bound_answers_at_the_root_splits_as_its_lower_alone` passes, and costs more than the 1.0 s a fast-set test may. On plain main at `509263778a` it runs in 3.035 s alone (`probe.yml` run 51541400239). `check-fast-set-times` read 3.909 s on PR 10396, whose app tests are red on this alone: 3,909 tests pass. Any PR that runs editor-core's fast set is red the same way.

**What done is.** The test runs under the bar, or is in the slow set of `.config/nextest.toml` with its cost.
