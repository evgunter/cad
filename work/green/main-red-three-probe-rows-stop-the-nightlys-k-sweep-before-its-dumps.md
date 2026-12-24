---
id: main-red-three-probe-rows-stop-the-nightlys-k-sweep-before-its-dumps
kind: issue
title: Main red: the probe-only sweep row must_carry_rule meters 24 samples against its pinned 21
status: open
opened: 2026-12-23
priority: P3
cost: E
refs: [9017, 9771]
---

Reported by the implementer of PR 9771, who ran the K sweep locally: the same three rows fail with the same values on main `b7109b6bc4`. Confirmed in the nightly's `k-lint (dev-probe)` logs. The rows compile only with the probe feature, so no PR's gate runs them.

| row | reads | last green nightly | first red nightly |
|---|---|---|---|
| `sweep` `k_report::dump_k_samples` (`crates/sweep/tests/k_report.rs:331`) | 51 `<unnamed>` samples, against 0 | 2026-12-19, `819bd42a26f` | 2026-12-20, `3cee88e99a8` |
| `profile` `review_s2_probe::gate_sequence_is_data_independent_within_a_class` (`crates/profile/tests/review_s2_probe.rs:102`) | the tail of the arc-by-arc sequence holds `fillet_half_turn`, and its reach and fit are asked in another order | 2026-12-19, `819bd42a26f` | 2026-12-20, `3cee88e99a8` |
| `sweep` `must_carry_rule::the_rule_meters_the_schedules_interior_stations_in_lane_or_out` (`crates/sweep/tests/must_carry_rule.rs:944`) | 24 samples, against 21; the 7 second-order ones agree | 2026-12-20, `3cee88e99a8` | 2026-12-21, `206ab869120` |

**What it costs.** `dump_k_samples` panics before it writes its CSV, so the large-K lint (pinned red, `work/instr/k-lint-dev-probe-large-k-gate-fails-on-51730-margins-once-the-sweep-runs.md`) has had nothing to read since 2026-12-20, and a new margin in band would not show. PR 9771's driver lint, over the same feature, is green.

**The tour's dump reads the same cause, larger** (nightly of 2026-12-23, run 51255719130): `demos/tour` `k_probe_brackets_no_body_at_eps_1e_9` and `_1e_6` count 757 `<unnamed>` samples, against the 104 pinned in `demos/tour/src/probe.rs` (`UNNAMED_PINNED`, for `work/onecopy/the-pair-section-placement-records-unnamed-samples-at-probe.md`). Its CSV is written before the assertion, so it says which scenes.

**Leads, none of them bisected.**
- **`review_s2_probe`:** PR 9017 (merged 2026-12-19 12:15Z, inside the window) added `fillet_half_turn` to `crates/profile/src`, so the pin is probably stale. Whether the sequence is still the same for two radii is the row's real claim: the assertion before it, `c == d`, passes.
- **`dump_k_samples`:** a decision reaches a shipped path without a name. The CSV's `shape` column would say which body; print it before the assertion.
- **`must_carry_rule`:** three decisions more on the out-of-lane pair, from a merge in `crates/topo/src` or `crates/geom-brep/src` between the two heads. They are one `contact_touch` and two `contact_ruling_apex`, the contact reader's (`crates/geom-brep/src/contact.rs`); the arm, wedge and second-order counts are as pinned.

**Done when** the three rows are green, or re-pinned with the reason, and the nightly's `k-lint (dev-probe)` row writes its dumps again.

2026-12-24 (tracker clean-up): `review_s2_probe` is fixed (PR 9825). `dump_k_samples`' 51 unnamed samples are also on ONEROUND's open `main-red-the-probe-records-unnamed-k-samples-since-pr-9529`, which names a likely merge.

**What is left (2026-12-24, tracker clean-up):** `must_carry_rule` alone. `dump_k_samples` and the tour's unnamed samples are on `work/onecopy/the-pair-section-placement-records-unnamed-samples-at-probe.md` now, with the CSV that `dump_k_samples` stops. This row is done when `must_carry_rule` is green, or re-pinned with the reason for its three contact decisions.
