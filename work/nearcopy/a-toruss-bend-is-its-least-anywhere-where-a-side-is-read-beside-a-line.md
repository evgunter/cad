---
id: a-toruss-bend-is-its-least-anywhere-where-a-side-is-read-beside-a-line
kind: issue
title: A side beside a line on a torus is read within the torus's least bend anywhere, and not its bend there
status: open
opened: 2027-01-02
priority: P3
cost: E
---

`geom_brep::min_radius_of_curvature` gives a torus `min(r, R - r)` at every point. That is the bound that a sagitta
wants. `boolean::join::within_its_bend` reads a side no farther out than that, so on a nearly horn-shaped torus
(`R - r` far less than `r`) the arm is next to nothing all round, on the outer side too, where the wall bends at `r`.

**What it costs**: a side that shows over `r` and not over `R - r` is not read. Its line passes, and a shell that no
other line sides is asked whether it lies on the other solid, and refuses where it does not. No document is known that
loses by it. It was found by reading, in the review of PR 11988.

**Done when** the arm there is the torus's bend at the point, or a row shows that no document loses by it.
