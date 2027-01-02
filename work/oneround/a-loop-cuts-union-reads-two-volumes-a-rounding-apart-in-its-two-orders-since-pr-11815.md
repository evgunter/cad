---
id: a-loop-cuts-union-reads-two-volumes-a-rounding-apart-in-its-two-orders-since-pr-11815
kind: issue
title: A loop's cut beside a first-pass section reads its union's volume 2e-12 apart in its two orders at 1e-6, since PR 11815
status: closed
opened: 2026-12-28
closed: 2027-01-02
priority: P2
cost: E
---


## What

`a_crossings_path_cut_in_is_made_only_where_its_closing_is_total::a_loops_cut_beside_a_first_pass_section_builds` (`crates/sweep/tests/a_crossings_path_cut_in_is_made_only_where_its_closing_is_total.rs`, slow set), at ε 1e-6: the corner box and the rod stub's union reads 8.977893778115554 in one order and 8.977893778132374 in the other, 1.9e-12 apart relatively, where `same_volume` allows 1e-12. Both orders build sound.

Since ONEROUND's PR 11815 (`86def8c49dd`, "A march's settle ends at its target or its count"; green at `b9062143059` just before it). Bisected locally by GREEN lane B over main's merges from the 12-27 nightly's commit `654cfd53fa`. The PR does not mention the row, so it is not re-blessed; the row is pinned at main's reading at 1e-6 (GREEN lane B, round 13).

## What would close it

The settle now runs to its target or its count of 256, so the two orders' sections may stop at points a rounding apart. Either the two orders read one volume again, or the row's bound is shown too tight for a section marched at 1e-6 and is stated with that reason.

## Closed (2027-01-02)

**The row's bound was finer than the measurement.** Each order's volume is a bracket,
and the row compared the two middles to 1e-12 of the volume. At 1e-6 each bracket is
1.8e-5 m³ either way, and asking for the resolution 1 ε in place of 1024 ε moves the
middle by 1.2e-6 m³. The two middles are 1.7e-11 m³ apart.

The bodies agree: the two unions' section curves have control points within 7e-16 m of
each other. Their volumes are split differently between the closed forms and the
quadrature (4.747 and 4.835 m³ closed), so the middles need not agree to any set digits.

The row now asks that the two brackets meet, and its pin is out.
