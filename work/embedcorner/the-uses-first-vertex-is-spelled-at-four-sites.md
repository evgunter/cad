---
id: the-uses-first-vertex-is-spelled-at-four-sites
kind: issue
title: Which vertex a face use leaves first is spelled at four sites of injective.rs with no home
status: open
opened: 2026-12-03
priority: P2
cost: E
refs: [which-end-of-an-edge-is-the-vertex-and-its-away-sign-is-spelled-at-six-sites]
---

## Finding

From the style review of PR 8056 (`embedcorner/which-end`), its S1
(`review/which-end.md` on `embedcorner/review-which-end`,
`3646eb8edd`).

Which vertex a face use leaves first, `if u.plus { ends[0] } else {
ends[1] }`, is spelled at `crates/topo/src/injective.rs:660, 4756, 7541,
7726` (at `3731f265f2`), with its sign spelled again at 2027 and 4616.
It is the same class as PR 8056's finding, one concept over: that PR
homed which end of an edge is a corner's vertex (`End`), and its sweep
named these sites as not its unit without filing them. The same review
notes the inverse of `End::of` spelled inline once
(`r.end.pick((e.ends[0], e.ends[1]))`, :10569, its S2), likely because
`End::pick` takes a tuple (S5).

## What is wanted

One home for the use's first vertex, beside `End`; each site argued as
asking that question before it is converted.

