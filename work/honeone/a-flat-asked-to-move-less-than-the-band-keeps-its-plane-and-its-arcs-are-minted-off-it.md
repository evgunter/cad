---
id: a-flat-asked-to-move-less-than-the-band-keeps-its-plane-and-its-arcs-are-minted-off-it
kind: issue
title: The axial offset door holds a flat asked to move less than ε, and mints its arcs on the plane asked for
status: open
opened: 2026-12-29
priority: P2
cost: E
---


Found in the review of PR 12197, and seen in a kernel run.

**What is wrong.** The axial door (`offset_charts_together_staged`,
`crates/topo/src/offset_axial.rs`) decides with `chart_moves` whether a chart
moves at all. One asked to move less than ε does not: it keeps its key and its
surface. Its `MovedChart::new` is still the surface at the distance asked for,
and that is what the pair's section is read on, what the corners are solved on,
and what the arcs are minted on wherever the other chart moves. The body then
wears one plane and has its edges on another, up to ε away.

**The pose.** A frustum of `tan α = 1/50` over `y ∈ [5, 20]`, its apex at the
origin and its axis `+y`, cut by the plane `x = 0` and notched by the brick
`[−0.05, wide] × [10, 11]`. `offset_charts_together` moves the flat by `0.8·ε`,
the wall in until its apex stands `20·ε` short of the near end, and the end at
`y = 5` by 1 along `+y`. The flat stays at `x = 0`. The four edges between it
and the wall are arcs of the hyperbola in `x = 0.8·ε`, each `0.8·ε` off the
flat that they bound. The body finishes, at ε = 1e-9, 1e-6 and 1.37e-12. Before
PR 12197 the near two were there, and the far two were rulings in `x = 0`.

**What to build.** Decide once, before anything is read, whether a chart moves,
and give one that holds its old surface for `new`. The pair here then meets in
its two rulings exactly.

P2: the edges stay within ε of the face, so the body is valid at its own
tolerance, and it takes an asked move of less than ε that is not zero.

**Done** when a chart that keeps its surface has its edges and its corners read
on that surface, and a row holds the pose.
