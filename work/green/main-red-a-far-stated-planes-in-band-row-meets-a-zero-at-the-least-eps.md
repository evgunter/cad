---
id: main-red-a-far-stated-planes-in-band-row-meets-a-zero-at-the-least-eps
kind: issue
title: Main red at 1.37e-12: a_far_stated_planes_in_band_reading_refuses_on_its_section meets a stored reading of zero
status: open
opened: 2026-12-27
priority: P2
cost: E
---

A fast row of `sweep`, red at the least ε on main `948e5ddd82`:
`a_vertex_on_a_grazing_plane::a_far_stated_planes_in_band_reading_refuses_on_its_section`
(`crates/sweep/tests/a_vertex_on_a_grazing_plane.rs:529`) stops at ψ
3e-5, l 1. Its stored reading is -8.8e-13, below ε, so it is a zero. The row
wants a reading in the band's gap, between ε and Kε, before it reads the
section. (Its message says the reading "lies in the band", which is what it
asks for and not what it met.) It is green at 1e-9 and at 1e-6.

A witness whose reading is in the gap at this ε would mend it. Not known:
what moved the reading, and since when it is red.
