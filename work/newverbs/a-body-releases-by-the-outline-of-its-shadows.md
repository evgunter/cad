---
id: a-body-releases-by-the-outline-of-its-shadows
kind: unit
title: topo::releases_along decides every body whose shadows are bounded, by whether two of them overlap
status: open
opened: 2026-12-26
priority: P1
cost: H
parent: a-body-is-certified-to-release-along-a-pull-direction
---

`topo::releases_along` (`crates/topo/src/release.rs`) proves a release by
parting the shadows of each two faces that lean one way (a strip between
them, a ring round one, or the rim of the convex hull of one), and refutes
one by any two faces that a line leaves and enters by. What is left is
`Release::NotDecided`. In `a_body_releases_along_a_pull.rs`
(`crates/sweep/tests/`) those are:

- **A step whose outline is not convex, on both sides of a plate**: a boss
  or a rib in the shape of an L. No strip, ring or rim parts the end of
  the boss from the face round it.
- **A round face that turns over beside another**: curved walls that run
  into each other, pulled across. The outline of its shadow is no edge. A
  knob pulled off its axis by more than about ε over its height is the
  same: its wall turns over beside its fillets.
- **A groove filled by another solid.** The two shadows overlap, and no
  line is doubled.
- **Many walls that lean within ε**, whose bounds add up past it though no
  line is that far off: ten slots, or four round holes.

It is P1 by its first: that is an ordinary moulded part, and of the drawn
parts that release about one in six is left undecided.

## Owed

1. **The winding of the outline.** The edges of two shadows are read
   against each other in the plane square to the pull. The two outlines of
   a step run along one line there by construction, so touching has to
   read as apart.
2. **The outline of a face that turns over**: its silhouette, as an edge of
   its shadow. A ruled face's is a line, and a sphere's a circle.
3. A torus whose axis is more than about 17° off the pull, whose shadow can
   lie on itself.
