---
id: cylinder-quadrature-integrates-loops-that-close-only-to-the-vertex-tolerance
kind: issue
title: The cylinder and torus closed forms integrate a loop that closes only to 3ε, and pad no junction gap
status: open
opened: 2026-10-10
priority: P3
cost: M
---


## What

Green's form is exact for a closed chart curve, and consecutive edges of a
loop meet only to the vertex tolerance. Every lane on a periodic chart
admits a junction through one decision (`geom_brep::props::closure`): it
is closed when its gap, less whole periods, exceeds the junction's stated
slack by under ε, and that slack is at least `VERTEX_SLACK·ε = 3ε`.

The quadrature pays for what it admits: the rotational lane closes each
loop's image chain with a connector per junction and pads the region
beside it (`connector_terms`,
`crates/geom-brep/src/props/quad/rotational.rs`), on the cylinder, the
sphere, the torus and the spiric walls. **The closed forms do not**
(`crates/geom-brep/src/props/curved.rs`):

- `cylinder_windings`' callers leave out `−(v − v_m)·turn` per junction
  (`v_m` the middle of the face's level range);
- `torus_chart_loop`'s leave out `−(F(v) − F(v_m))·turn` and
  `−(G(v) − G(v_m))·turn`.

Their sums read each edge's own span, and the short turn across a junction
enters only the winding count.

## The shape of a fix

The connector term and its pad, as the rotational lane takes them. The
closed forms' chart ends are thin already, so the enclosure pays for the
gap alone.

(2026-12-24) Trimmed to the closed forms. Re-banded P2 to P3 and re-priced
H to M: the quadrature that this row was filed on is fixed, and what
remains is a term of a few ε that no body has been shown to turn on.
