---
id: an-edge-that-crosses-a-faces-plane-within-the-gap-is-undecided-however-far-the-face-is
kind: issue
title: An edge that crosses a face's plane with a lever in the band's gap is undecided however far the face is
status: open
opened: 2026-12-25
priority: P2
cost: E
---

Found by the review of PR 10922 (draw 11 of its 1,500), and the same on main.

The census places where an edge crosses a face's plane by a quotient, and
reads the quotient only where its lever, the edge's rise through the plane,
is decided (`pierce_span`, `crates/topo/src/census.rs`). With its ends a few
eps on either side of the plane, the lever is in the gap, and the pair is
undecided (`CensusRead::PierceLever`). Where the edge runs is not asked. In
draw 11 the two solids stand 0.56 m apart, and the census refuses at `f64`.

**What may cure it:** no place on the edge matters where the whole edge
stands clear of the face. `faces_apart` and the face's own box are at hand for
that. It would be asked only where the lever is undecided, so no decided pair
moves. One reader for "stands clear" is being built for the pairs of faces
(`a-face-pair-that-stands-apart-leaves-its-planes-undecided-tilt-on-the-record`).

**Done** when draw 11's pose is clean at `f64`.
