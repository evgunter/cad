---
id: a-ring-on-a-round-face-has-two-readers-and-needs-one
kind: issue
title: A ring on a cylinder, cone, sphere or torus is placed by a path and then by the new face, and the second alone reads every ring that the first does
status: closed
closed: 2026-12-26
opened: 2026-12-25
priority: P2
cost: M
---

**Closed** (2026-12-26) the other way about: the path stays and the read
through the point-in-face door goes. Since PR 11206 a path arrives on the new
piece's own boundary and needs no point outside it, which was the door's one
reason. It starts at the ring's vertices and then at the middles of its
edges (`path_ring_side`), so a ring whose every vertex is on the run is read
too, and a spline wall with it. The table below measured the path of before.

**As filed.** `ChordJoiner::rehome_rings` (`crates/topo/src/chord_join.rs`) reads the side
of a ring on a curved face by a path to the old face's outline
(`path_ring_side`), and where no path says and no partner places it, by
whether the new face holds its points (`ring_in_face`, through
`contain::placement_on_carrier`). On a cylinder, a cone, a sphere and a torus
the second answers all that the first does.

**Measured** at `f64`, default ε, opt 1, the path first and the door straight
after it, over the rings of the `bored` 0 to 100, `curved` 0 to 40 and
`seamtube` 0 to 64 families of `hunt.rs` (`review/join-order` at 405ff28b82):

| surface | rings that both read | on two sides | path | door |
|---|---|---|---|---|
| cylinder | 1,269 | 0 | 822 ms | 635 ms |
| cone | 3 | 0 | 0.6 ms | 1.4 ms |
| sphere | 5,448 | 0 | 1,478 ms | 1,221 ms |

The path read no ring that the door did not, and 345 on a sphere that it did
not read, the door did. The path went first and so met the colder caches, so
the door is not shown to be cheaper, only not dearer.

**Done when** those four surfaces ask the door alone. The path stays for a
spline wall, where the door reads nothing yet
(`the-spline-placement-read-certifies-no-second-in-trim-foot`), and for the
winding of an island. To be shown first: that over a box the door leaves no
reading open that a path decides, by the leaves of the documents that drive
such a ring, and a torus, of which these families hold none.

