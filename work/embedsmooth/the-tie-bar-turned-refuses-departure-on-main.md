---
id: the-tie-bar-turned-refuses-departure-on-main
kind: issue
title: the_tie_bar_turned_is_embedded is red on main: the tie bar's T ∪ P turned refuses Departure on 1v9/3v1 across 6v7
status: closed
opened: 2026-12-12
priority: P1
cost: M
refs: [main-red-the-tie-bar-turned-refuses-departure-across-its-torus-wall-edge, 8821]
pr: 9115
branch: embedsmooth/tie-bar
closed: 2026-12-13
---

## Finding

From `embedsmooth/reflex-carrier` (2026-12-12). `sweep::all
a_torus_wall_corner_against_its_cutting_plane::the_tie_bar_turned_is_embedded`
(a slow-set row, `crates/sweep/tests/a_torus_wall_corner_against_its_cutting_plane.rs:340`)
is red on main. The panic is:

```
the tie bar's T ∪ P turned about a generic axis: Refused(Uncertified { a: FaceKey(1v9), b: FaceKey(3v1), shared: Edge(EdgeKey(6v7)), arm: Departure })
```

**Evidence that it is main's.** A hosted probe of the row on a head whose
tree is main `7a955e622a` exactly (run `48596672433`, the branch's commit
`d15a8f9a53`) is red with this panic. The same panic shows on PR 9049's
slow-set job, both before and after that PR merged main of 2026-12-12.
The row was pinned embedded by PR 8575 (`7d37af6024`), so a change
since then moved it. That change is not bisected. The same probe found
31 other slow-set rows of `sweep` and `topo` red on main (the probe's
log), outside this row.

**Why it matters now.** The gate runs a slow-set row on any PR that
edits its file. Every PR that touches this test file is red there
until the row is fixed or re-pinned.


## 2026-12-13: bisected to PR 8821; the run's share is read off the span

**Still red on main `ff5ac60ca9`**, locally, with the same panic.

**Bisected** (local, `git bisect --first-parent` over the merges since
`7d37af6024` that touch `crates/`): PR 8821 (`embedsmooth/lift-corners`,
merge `6de2859552`) turned it red; its first parent `7f7dcd2630` is
green.

**What the pair lost.** PR 8821 made each use's chart ends
(`Use::image`) its joint's one enclosure (`clearance::image_ends`): the
hull of the meet and both images' own values. Before it, an end at a
corner was the meet alone (`corner_or_map`). Swapping the old ends back
in reader by reader (a local probe, not committed) found the readers
that move the verdict: `run_params`, and `iso_params` beneath it.
`run_params` read a run's share of a chart coordinate line from the
vertex by mapping the image's ends to the span's (`iso_params`' affine
fit). Under the enclosure the vertex's end of the image is a few ulps
wide (on the tie bar's torus the meet `1.7432049482794805` hulled with
the map's `…802`). So the share's parameters began a few ulps past the
vertex's end of the span, outside the shared edge's piece, and
`Along::under_graph` did not hold. The old reading put the end on the
meet exactly: sound only by the joint concession, which PR 8821
rightly stopped leaning on here.

**The fix** reads no image there. On a line whose moving coordinate is
affine in the edge's parameter (`affine_line`, the check `iso_params`
already made), a fraction of the image from the vertex is the same
fraction of the span from the vertex's end, so `run_params` takes it
off the span (`segment_params`), as it already did for a plane's line.
At the vertex the parameter is the span's end exactly, with no reading
of a joint at all. The row is green; pinned by
`a_runs_share_of_a_coordinate_line_starts_at_its_vertex_exactly` (red
when the share is read through the image's ends) and by the affine
check row's new assertions (red without the check).
