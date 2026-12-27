---
id: main-red-a-far-stated-planes-reading-lies-in-the-band-at-the-least-tolerance
kind: issue
title: Main red at the least tolerance: a far-stated plane's stored reading lies in the band
status: open
priority: P2
cost: E
opened: 2026-12-27
---


`sweep`'s `a_vertex_on_a_grazing_plane::a_far_stated_planes_in_band_reading_refuses_on_its_section`
(`crates/sweep/tests/a_vertex_on_a_grazing_plane.rs`) fails at the least tolerance, 1.37e-12, on plain main at
3d0747f69d2, by its own assertion on the pose:

> ε 1.37e-12 ψ 3e-5 l 1: the stored reading -8.821753704899351e-13 lies in the band

Hosted: https://github.com/evgunter/cad/actions/runs/52027759304. At 1e-9 and 1e-6 it passes, on
`boxfinish/a-landing-asks-the-whole-stretch`, which has that main merged.

**Not looked at**: which commit brought it, and whether the pose or the reading moved.
