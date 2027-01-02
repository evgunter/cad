---
id: main-red-a-small-window-in-a-donut-passes-the-fast-bar
kind: issue
title: Main red in closure: sweep's a_small_window_in_a_donut_is_sound costs 2.4 s alone, past the fast set's 1 s bar
status: closed
opened: 2026-12-25
priority: P2
cost: E
closed: 2027-01-02
---


Found by SECTCONE's tangent-circle-clear lane (PR 10843's fix pass), in its `closure.yml` run, and measured on main alone.

`sweep` `a_torus_is_claimed_once::a_small_window_in_a_donut_is_sound` (`crates/sweep/tests/a_torus_is_claimed_once.rs`, last touched on main by `d84df735dd`, SCALAR) is in the fast set and costs more than its 1.0 s bar:

- closure 51841383465 on PR 10843's head `1d27b67133`: "costs 2.509 s (fastest alone 2.873 s on a runner at 1.145x the median one ...; bar: any fast-set test: 1.0 s)". It is the run's only red; its 10987 tests all pass.
- probe 51845714123 (`sweep`, filter `test(/a_torus_is_claimed_once/)`, default ε) on main `0421eee515` alone: 2.356 s, the row alone. The same probe on PR 10843's head (51845716633): 2.206 s.

## Done when

The row is in the slow set (`.config/nextest.toml`) with its hosted times, or made faster than the bar, and main's closure is green on it.

## Closed (GREEN, lane C, round 19)

Settled on main: commit `4acdaade5b4` ("green: the small donut window joins the
slow set", 2026-12-25) put `a_torus_is_claimed_once::a_small_window_in_a_donut_is_sound`
in the slow set of `.config/nextest.toml`, where it still is on main.
