---
id: a-meridian-leg-is-exact-against-a-spiric-edge-off-its-torus-read-the-other-way
kind: issue
title: A meridian leg against a spiric edge is read across the edge's plane, so a station near an edge off its torus is set aside; the edge across the meridian's plane would decide it
status: open
opened: 2026-12-23
priority: P3
cost: M
---


Filed by EMBED's `embed/leg-over-edge` lane, which mended the wrong
side
(`work/embed/a-region-reads-an-edges-plane-for-its-trim-though-the-edge-stands-off-its-torus.md`)
and left the direction table as ratified (PR 7301).

**What happens.** The table (`direction`,
`crates/geom-brep/src/curve_pair/on_surface.rs`) reads every leg but a
plane's `u`-line across a spiric edge's plane. Where the edge stands
`m` off its torus, the leg's root is up to `m / sin θ` from the edge's
foot, `θ` the angle between the oval's plane and the torus. The arm now
hands that on as the meeting's reach (`OnSurface::meet`), and the region
sets a path aside where the reach leaves the side open. So a station
between the section and the edge is undecided: for an edge 0.9e-9 off
the torus (3, 1) with its plane 1.995 from the axis, up to about twelve
times 1e-9 from the edge.

**Why the other way would decide it** (by reading, not built). A
meridian's plane holds the axis, so it holds the torus's normal at every
point of the meridian. A point of the edge is in it exactly where the
point's foot is on the meridian, so a root of the edge across it is
right however far off the torus the edge stands. The `(Spiric, Plane)`
arm that reads it is built (`curve_face::spiric_plane`).

**Why the table reads as it does.** Its rule cuts with the plane of the
curve that is transversal to the surface all along itself. The oval's
plane qualifies because it stands inside the inner equator, but it is
all but tangent where it stands close to it. The meridian's is normal
everywhere, so the rule is met by both and the better one is the
meridian's. A parallel leg has no such choice: its own plane is tangent
to the torus along the crest.

**To decide.** Changing the meridian × spiric row changes a ratified
table, so it goes to Ev. The gain is stations decided near an edge off
its torus, never a side made right. No door is known to build such an
edge.

Banded 2026-12-24 (tracker clean-up): P3, stations left undecided on an edge no door is known to build.
