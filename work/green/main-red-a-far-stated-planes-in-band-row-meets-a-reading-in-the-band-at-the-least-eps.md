---
id: main-red-a-far-stated-planes-in-band-row-meets-a-reading-in-the-band-at-the-least-eps
kind: issue
title: Main red at 1.37e-12: a_far_stated_planes_in_band_reading_refuses_on_its_section meets a stored reading in the band
status: open
opened: 2026-12-27
priority: P2
cost: E
---

A fast row of `sweep`, red at the least ε on main `948e5ddd82`:
`a_vertex_on_a_grazing_plane::a_far_stated_planes_in_band_reading_refuses_on_its_section`
(`crates/sweep/tests/a_vertex_on_a_grazing_plane.rs:529`) stops with "ε
1.37e-12 ψ 3e-5 l 1: the stored reading -8.8e-13 lies in the band". It is green
at 1e-9 and at 1e-6.

The row asks that its stored reading be outside the band before it reads the
section. No cause is traced. Not known: since when it is red.
