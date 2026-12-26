---
id: a-thin-parabola-slice-builds-at-1e-6-and-its-own-step-file-refuses-at-rest
kind: issue
title: A thin slice of a cone builds at ε 1e-6 and refuses at rest when its own STEP file is read back
status: open
opened: 2026-12-26
priority: P3
cost: M
---


Found by `importgate/conic-cut-cones`; main at `cc5614bd7` does the same.

A cone of radius 0.2253595521017862 at `y = 0` and apex at
`y = 2.1507404340111456`, cut parallel to a generator by a plane 0.2125768 m
from the axis at `y = 0`, the piece beyond the plane kept (about 13 mm thick
at its foot), and the whole moved off the axes. At ε 1e-6 the Boolean builds
it and it is held at rest, `step_export` writes it, and `import_step`
refuses the assembled body with one verdict of the at-rest gate: "how two
edges of the body lie against each other is undecided". The same piece with
the plane up to 0.9 mm farther out refuses too (ten of ten), and at 1e-9 all
ten come back.

The pose: turned about y by 2.056383600217816, then about (0.3, 0.4, 0.866)
by 1.1097355726775016, then moved by (1.1871655900989286, 1.06672005206075,
1.444354320363724); the cutter is turned about y by 0.7 before it.

Not traced. The native body and the imported one are one description, so
what differs is a number that import re-derives.

## Done when

The piece comes back at 1e-6, or the Boolean refuses it for the same reason.
