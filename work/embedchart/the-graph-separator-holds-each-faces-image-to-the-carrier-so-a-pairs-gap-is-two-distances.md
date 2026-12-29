---
id: the-graph-separator-holds-each-faces-image-to-the-carrier-so-a-pairs-gap-is-two-distances
kind: issue
title: The graph separator holds each face's image to the edge's carrier by membership, so a pair may meet unread within two distances of ε, not one
status: open
opened: 2026-12-24
priority: P2
---


## Finding

From PR 10438, whose carrier arm had the like and now decides one sum.
DESIGN's "A side, and the order it is read at" concedes how far the lower
orders could carry two pieces across each other "only within ε", one distance
for the pair. The graph separator (`graphs_of`, `Along::under_graph`,
`crates/topo/src/injective.rs`) can concede two.

**What is held, and by which decision.** `ψ` vanishes on the shared edge's
carrier over the graph's piece. Each face's side on the edge is read zero there
by membership: its parameters lie in the piece, and no value of `ψ` is read
along it. The side is that face's own image of the edge, which stands off the
carrier by up to its row's envelope, decided within ε at the row's certificate
(`geom_brep::PcurveCertificate::envelope`); on a plane that stores no row, by
the carrier's distance from the plane, decided within ε at the edge's
(`Certificate::carrier_off`).

**What the total is.** One face may dip across `ψ` by its image's distance and
the other by its own, so the two may meet unread within a strip as deep as the
two together: 2ε as decided. Neither certificate asks the sum.

**How large it is on a body.** On the spline section edges of the 26 results
that PR names, at ε 1e-6, 1e-9 and 1e-12, no recorded envelope is over 0.13 ε,
so no pair's two are over 0.26 ε. No body is known where the two pass ε, which
is why this is P2.

## What to build

Decide the two images' distances summed, once, where a graph is built over an
edge, as `geom_brep::Certificate::image_within` does for the carrier arm; a
pair whose sum is not within ε is not parted by the graph. Read first which
bodies hold an edge that only the graph parts and whose envelope is a bound
that stopped early: limb 2's rounds stop at the first that clears the band, so
a recorded bound may be far above the distance.
