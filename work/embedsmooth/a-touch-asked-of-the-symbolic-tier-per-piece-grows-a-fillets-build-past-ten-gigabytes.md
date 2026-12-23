---
id: a-touch-asked-of-the-symbolic-tier-per-piece-grows-a-fillets-build-past-ten-gigabytes
kind: issue
title: The whole-edge contact reader asks a touch of the symbolic tier piece by piece, so a fillet at Sym<Interval> that built in 1 GB passes 5 GB unfinished, and the composed tour's rows take the nightly's runners
status: dispatched
opened: 2026-12-23
priority: P1
cost: M
branch: embedsmooth/contact-asks-the-tier-once
---

Found by GREEN lane D on 2026-12-23, bisecting VIGIL's `work/green/main-red-the-composed-tour-interval-rows-outgrow-a-hosted-runner.md`.

## Measured

`editor-core`'s `all` built at opt-level 1 with the test crate at 0, default ε, one test to a process, its resident memory read every second and the process stopped at the cap named. `48ce8e0285` is the first parent of PR 9514's merge, `cee484d9fd` the merge, `404d79063d` main on 2026-12-23, `a3bea73aa7` the head of the open PR 9707.

| row | `48ce8e0285` | `cee484d9fd` | `404d79063d` | `a3bea73aa7` |
|---|---|---|---|---|
| `lanes` | passes, 485 s, 5.4 GB | 9.0 GB at 411 s | 9.0 GB at 365 s | not run |
| `zero-width` | passes, 707 s, 5.4 GB | 7.2 GB at 252 s | not run | not run |
| `spine` | passes, 423 s, 1.2 GB | 5.0 GB at 297 s | 4.0 GB at 279 s | 4.0 GB at 205 s |
| `box` | passes, 270 s, 1.1 GB | 5.0 GB at 197 s | 4.0 GB at 136 s | 4.0 GB at 107 s |

A figure with no "passes" is where the run was stopped, still growing by about 1 GB a minute. The rows, all of `editor-core::all`:

- `lanes`: `the_lanes_record_alike_at_the_nominal_interval::die_composed_tour`
- `zero-width`: `a_zero_width_replay_of_the_slowest_witnesses_records_alike_interval::die_composed_tour`
- `spine`: `a_fillets_spine_token_reads_alike_at_every_scalar::a_fillet_whose_spine_has_rounding_width_builds_at_every_scalar_at_the_nominal`
- `box`: `a_fillets_spine_token_reads_alike_at_every_scalar::a_fillet_over_a_box_on_its_radius_passes_the_mint_at_the_pair` (at ε 1e-12 it is red besides, on BOXFINISH's `a-fillet-over-a-box-on-its-radius-escalates-its-contact-edge-on-the-touch-hull-at-1e-12`)

Only the default ε was run here. The nightly saw the same at 1e-6 and 1e-12.

PR 9707 does not take this back, unlike the curved cuts of `the-whole-edge-contact-readers-turn-bound-runs-curved-cuts-three-times-slower`: this is another cost of the same reader.

## Where it goes

Twelve stack samples of `spine` at `cee484d9fd` and five of `lanes` at `404d79063d` all stand in one place: a fillet's `attach_contact` (`crates/sweep/src/blend/surgery.rs:6571`) asks `must_carry_over_edge` (`crates/geom-brep/src/dihedral.rs:1959`), whose cover `decide_cover` reads piece by piece, and `classify` (`crates/geom-brep/src/contact.rs:890`) decides each piece's touch. At `Sym<Interval>` a touch the numbers do not settle is asked of the symbolic tier (`discharge_checked`, `crates/geom-core/src/sym.rs:5025`), which expands the margin's form (`form_in`, `:4332`).

Inferred, not measured: every piece's bound is a margin of its own, so every halving (to `DEPTH` 10, within `READS` 512, `contact.rs:107`) hands the tier new forms to expand, and the node's memos keep them until the node ends. How many pieces these edges take, and which form is the large one, was not read off.

This is the build itself, at the scalar a drive replays at. A user's analysis over a filleted part would pay it too.

## What it costs main

The process reaches 14 GB resident with 13 GB of swap on a hosted runner, and the nightly's legs that hold these rows have lost their runners since 12-21. The same rows cost PR 9883's gate its runner twice on 2026-12-23.

## Fix

Options, not weighed here: ask the tier once, of the whole edge's form (an identity of the edge is an identity of every piece), and read the pieces by their numbers alone; or let a piece ask the tier only where no halving is left; or bound what one edge's reading may add to the node's memos. The verdicts of these rows should not move.

Done when `spine` and `box` are back near 1 GB, and `lanes` and `zero-width` near 6 GB, each finishing in the minutes it took at `48ce8e0285`.

Reproduce, with an eye on the process's memory: `cargo nextest run -p editor-core --ignore-default-filter -E 'test(=a_fillets_spine_token_reads_alike_at_every_scalar::a_fillet_over_a_box_on_its_radius_passes_the_mint_at_the_pair)'` at `48ce8e0285` and at `cee484d9fd` (default ε; the quickest of the four).

## Repaired at these rows' widths by PR 10178

Timed per decision on `box`, the numbers read every touch Zero, and the tier was then asked whether the Zero is an identity, which only marks it proven. It answered no, at about 110 s and 690 MB for each of the eight first-cut pieces; none was halved. The form is the hull bound's nested maximum over a piece's coefficients. A contact margin is now decided as a bound (`Margin::hull_bound`): on its number, then on its expression's first-order enclosure, and by the identity test only where neither decides.

CPU time and peak resident memory on one box, at `48ce8e0285` and at the PR's head before its review (`8b08e9b682`); after it (`f2cb455816`) `box` takes 625 s and 1.28 GB:

| row | before | after |
|---|---|---|
| `box` | 676 s, 1.25 GB | 713 s, 1.26 GB |
| `spine` | 1577 s, 1.35 GB | 1729 s, 1.22 GB |

On hosted runners `zero-width` passes in 697 s (probe 51407662455) and `lanes` in 356 s (probe 51413736242, on a main that has PR 10097, whose absence had left `lanes` red).

**Left before this closes:** the peak memory of `lanes` and `zero-width`. `lanes`, run alone under a 5 GB limit on its address space, ran out at 1,089 s of CPU with 4.3 GB resident, so its peak is above that; it was 5.4 GB before PR 9514. Probe 51455521069 (branch `embedsmooth/contact-asks-the-tier-once-peak-probe`) reads both peaks: each row panics on purpose with "ROW GREEN" and its peak. A wider parameter than these rows hold is `a-touch-over-a-box-wider-than-its-first-order-read-still-costs-gigabytes`.
