---
id: an-elbow-cut-by-a-drill-refuses-its-slab-exit-at-1e-6-since-pr-12050
kind: issue
title: At ε 1e-6 an elbow cut across its joint by a drill refuses its section's slab exit, since PR 12050
status: closed
opened: 2026-12-30
priority: P2
cost: M
closed: 2027-01-02
pr: 12424
branch: importgate/region-bounds-the-search
---


## What

`step-import::all a_pipe_is_cut_across_its_joint::an_elbow_is_cut_across_both_halves_of_its_joint`
(`crates/step-import/tests/a_pipe_is_cut_across_its_joint.rs`) fails at ε 1e-6:

> Elbow { r: 0.01, ring: 0.03, bend_first: true, split: 0.4, turned: 0.7 }, native, cut
> by drill: the Boolean cannot build the section where the first operand's cylinder
> face meets the second operand's cylinder face: ssi: whether the traced branch has
> left the domain's slab is undecided: margin -8.712714132549232e-6 lies inside the
> ambiguity band (1e-6, 9.999999999999999e-6)

The 12-29 nightly passed it at the default ε and the least.

**Turned by this program's PR 12050** ("every pair traced in R3 is read over the
region its own faces can share", merge `365fdae3026`): green at `47728b6705f` just
before it, red at the merge, bisected locally by GREEN lane A over main's merges from
the 12-28 nightly `2d867c8eb8d`. Still red so on main `f398916ed7e`.

Why the trace's exit from the region PR 12050 reads now lands 8.7e-6 m inside the
widest band was not traced.

## What would close it

Read whether this pair's own region should end there, or the exit be read against
another of its edges, so the elbow cuts at 1e-6 as at the other ε. A fix takes the
pin out. Pinned at 1e-6 from
`work/green/main-red-fifty-six-new-nightly-rows-and-the-teapot-at-ea04d42367.md`.

## Closed

With PR 12424 a march ends where its curve crosses the region's sphere, and decides
no margin there, so the elbow is cut and drilled at 1e-6 as at the other ε. The
pin is out.
