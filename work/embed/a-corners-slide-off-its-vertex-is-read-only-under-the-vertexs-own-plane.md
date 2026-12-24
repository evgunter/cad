---
id: a-corners-slide-off-its-vertex-is-read-only-under-the-vertexs-own-plane
kind: issue
title: A corner's slide along its face off its vertex is read only under the plane through the vertex's stored point
status: open
opened: 2026-12-23
priority: P3
cost: M
---


## Finding

Found by the review of PR 10100, and the same on main before it.

`sign_on`'s `Zero::Point` arm (`crates/topo/src/injective.rs`) reads a corner at a listed vertex by `ψ`'s value there, within ε. Under the plane through the vertex's stored point (`Anchor::At`) it reads the corner's slide along its face off that point as well (`Presented::slid_from`), since a plane steep to the slide sees little of it. Three separators skip the slide:

- **a face's own carrier** (`first_order`'s carrier arm, which lists no vertex): a corner slid 2.3 to 2.6ε off the vertex is certified;
- **a plane through a shared line edge** (`Anchor::Through`);
- **a conic's own plane or sphere** (`Psi::Linear`, `Psi::Carrier`).

The review also moved a wall's convex corner 1 mm along the wall with the vertex still listed where it was, and the pair was certified.

**No finished body reaches it.** Tier 3 decides each edge's end within ε of its vertex (the end pin), so a corner slid further belongs to no body the question is asked of. What is missing is the reader's own guard, not a known wrong certificate.

**To do.** Read the slide wherever a corner is read zero, or say at the code that it rests on tier 3's end pin there and hold a row to it.
