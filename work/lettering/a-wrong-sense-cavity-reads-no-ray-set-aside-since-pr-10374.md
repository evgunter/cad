---
id: a-wrong-sense-cavity-reads-no-ray-set-aside-since-pr-10374
kind: issue
title: A wrong-sense spline cavity reads none of its aimed rays as set aside since PR 10374, so the gate's refusal is not shown
status: open
opened: 2026-12-28
priority: P2
cost: M
---


## What

`spline_subtract_intersect_census::a_wrong_sense_cavity_whose_rays_are_all_set_aside_is_refused_at_the_gate` (`crates/sweep/tests/spline_subtract_intersect_census.rs`, slow set): a brick less a needle leaves a cavity of four NURBS walls; turned the wrong way round, every ray aimed at its six faces should be set aside and the gate should refuse it. On main `8d9204a1f14` the shell aims read `["Ok(Side(Out))", "Ok(Side(Out))"]`, so none is set aside (0 read, 1 expected), and the refusal the row is about is not reached.

Since NEWVERBS's PR 10374 (`6ca31ed8e1a`, "A section sweeps along a screw"; green at `fd46e8799ba` just before it). Bisected locally by GREEN lane B over main's merges from `977a256b55` at the default ε. The PR does not mention the row, and its own run left the rest of the slow set out, so the move is not re-blessed. The row was found by CIW's `work/green/main-red-five-slow-rows-fail-before-the-escalation-pr.md`.

The worry is that a wrong-sense cavity's rays now read a side, so a body turned inside out may read as an ordinary one where the gate should refuse it.

## What would close it

Find what in PR 10374 lets an aimed ray at the turned cavity read `Side(Out)`, and either restore the setting aside or show that the side is right and state it in the row. The row is pinned at main's reading (GREEN lane B, round 12); the fix takes the pin out.
