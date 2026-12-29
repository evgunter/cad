---
id: a-loop-that-no-edge-is-on-crosses-a-cavity-silently
kind: issue
title: A shell whose hole comes through its rod's far wall builds a cavity that crosses itself, and says nothing
status: open
opened: 2026-12-29
priority: P0
cost: M
---

A blind hole near a rod's side can clear the rod's far wall, and on the walls moved
in run through it. `topo::shell` then answers `Ok` with a cavity that crosses
itself. Tier 3 passes, and the volume is too large. Of 100 blind holes drawn to
come within twice the inset of the rod's side, 11 shell so, by 2e-6 to 1e-3 of the
volume. `shell_pipe_tee::a_floor_through_the_cavitys_far_wall_shells_silently`
holds one.

The moved hole's wall and the moved rod's meet in two loops: the mouth, whose
edges the shell has, and the far one, which is on no edge. In each of the 11 the
far loop has come up onto the hole's wall above its floor. In none of the 20 of
those holes that shell to their closed volume has a loop with no edge on it done
so. That is read off the closed forms of the two walls, and nothing in the kernel
reads it.

The pair's section is followed whole, once for its edges
(`offset_derive::PairSection`), so every loop of it is at hand when the edges are
planned.

## What it should say

After the edges are planned, a loop of a pair's section that no edge claims lies
outside at least one of the two moved faces. Where a point of it is decided inside
both, the cavity crosses itself, and the shell refuses, naming the two faces.

## To settle

- A loop that is inside both faces only for a part of it. It then crosses an edge
  of one of them, so one point of it does not answer.
- A reading in the band.
- The words, and their way out: a thinner wall, or a hole that is not so deep.
- What it costs: each such loop is already followed, and the readings against the
  two faces are new.
- What it cannot see: two faces that cross and share no edge. The hole's floor and
  the far wall are such a pair, and are caught only because the hole's own wall
  comes through there too. `work/embedgate/the-f64-cavity-gate-refuses-thirty-two-valid-shells.md`
  is the check of every pair.

## Done when

The 11 refuse, and every row of `shell_pipe_tee` that shells still does.
