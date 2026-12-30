---
id: a-loft-far-from-the-origin-refuses-at-interval-past-degree-one
kind: issue
title: At Interval a tilted loft a kilometre from the origin refuses past v-degree 1, after half a minute
status: open
opened: 2026-12-24
priority: P3
cost: M
---


## Found (SECTARMS, 2026-12-24)

A loft of squares through three sections at v-degree 2, or four at
v-degree 3, placed on a tilted frame at `(700, -600, 400)`, refuses at
`Interval`, where the `f64` loft builds:

    an Euler operation of the assembly refused: edge 5v1's description
    does not certify: the carrier's incidence on its chart (not a sampled
    check) escalated: enclosure [0e0, 6.236756109998556e-8] cannot be
    classified against the ambiguity band (1e-9, 1e-8)

(1 cm squares, v-degree 2, default eps; `5.2e-7` at v-degree 3.) Of 24
such lofts (sizes 1 cm, 1 m and 100 m; straight and tapered to 0.7) the
ten that refuse are all at degree 2 or 3, in both forms of the walls: the
planes that `loft_body` stores and the nets that
`sweep::test_support::loft_body_on_nets` keeps. So the width comes from
the assembly before a wall's form is read. At v-degree 1 every one
builds, and so does every one at the origin.

Each refusal takes 26 to 45 s in a debug build; a loft that builds takes
under 0.3 s.

**Done when** a loft of point sections there builds at `Interval`, or
refuses at once, and
`crates/sweep/tests/a_lofts_flat_wall_is_a_plane.rs::an_enclosure_reads_the_same_kinds`
asks that pose at every degree.
