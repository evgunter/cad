---
id: the-vertex-probe-could-ask-one-vertex-of-each-part-that-touches-nothing
kind: issue
title: The at-rest check probes every vertex of a part against the other, though vertices joined by edges that touch nothing share one side
status: closed
opened: 2026-12-23
priority: P3
cost: M
closed: 2026-12-24
---

Filed by the lane of PRs 10096 and 10154, which measured it and did not
build it. **Dropped, 2026-12-24.** With the
side at infinity read once per selection
(`a-selections-aimed-side-read-is-repeated-on-every-missed-query`), the
strict form saves 0.94 s of 5.35 on `heat_sink#v7` and nothing that can be
measured on the other five (0.15 s of 5.03 on `kitchen_sink#v4`). That does
not pay for what it gives up, below, so it was not put to Ev. The table
here is the one taken before that change.

## The change

Arm 2 of the census's cross-solid backstop
(`census::backstop_instance_containment`) places every vertex of one solid
against the other solid's material. An edge that meets nothing of the
other solid has both its ends on one side. So the vertices could be
joined along such edges, and one vertex asked for each joined part.

**The strict form is the only one to offer.** It joins nothing at a
vertex, edge or face that a finding, a record or an in-band answer names,
nor at the ends of such an edge or the corners of such a face, and a
finding that names no entity turns it off. The form first measured joined
through a vertex on the other's boundary, which can lie between two sides,
and could then miss a vertex inside without saying so.

## What it would save

Release, one process at a time, five interleaved rounds (three for
`die_composed`), medians in seconds per `drive()` over one box, on the
tree where the box run no longer skips the at-rest check. Columns are
cumulative.

| case | main | that tree | +10096 | +10154 | +strict |
|---|---|---|---|---|---|
| `pin_in_bore#v37` | 0.46 | 4.02 | 3.21 | 2.62 | 2.47 |
| `pin_in_bore#v0`, eps 1e-5 | 0.55 | 4.24 | 3.45 | 2.81 | 2.85 |
| `kitchen_sink#v4` | 1.04 | 6.51 | 6.42 | 5.66 | 5.38 |
| `heat_sink#v7` | 3.24 | 8.41 | 6.35 | 6.09 | 4.36 |
| `measured_web#v6` | 0.65 | 0.85 | 0.85 | 0.81 | 0.82 |
| `die_composed#v18` | 32.6 | 34.6 | 33.5 | 32.7 | 32.4 |

About 2.0 s on `heat_sink#v7`, perhaps 0.4 s on `kitchen_sink#v4` (0.07 to
2.36 by round), and noise on the other four.

## What it gives up

The probe is the net under the sweeps. If a sweep missed a place where an
edge passes into the other solid, today the vertex past that place still
reads inside, and the overlap is reported. With this change that vertex
may not be asked, and **the overlap would be accepted in silence**.

No such bug was found. Over the per-PR suites of topo, editor-core, sweep
and step-import at `f64`, none of 5,876 orderings changed its outcome in
the strict form, which asked 30,553 vertices where 45,175 are asked today.
No joined part held a vertex inside and another outside. With the findings
ignored when joining, topo's suite alone gave 51 such parts, so the count
does see the case.

## In plain words, had the question been put

When a drawing puts parts together, the kernel checks that no two of them
overlap. First it looks for every place where the surfaces touch or cross.
Then, for each pair of parts, it takes every corner of one and asks whether
that corner is inside the other. The second step should never find anything
that the first one missed: it is a safety net in case the first has a bug.
The proposal is to ask about fewer corners. Where a run of edges is known
to touch nothing of the other part, all its corners are on the same side,
so one of them can answer for the rest. It would cost roughly 60 lines of
code plus tests. If the first step ever misses a place where an edge passes
into the other part, the net could miss it too, and nothing would say so.
