---
id: a-torus-cut-by-a-plane-refuses-its-own-union
kind: issue
title: A torus cut by a plane off its axis refuses the union of its two parts: a corner measures an edge the glue decided
status: open
opened: 2026-12-24
priority: P0
cost: M
---


Found by the review of PR 10351 (head be45f7af37, base the same), ε 1e-9.

A torus (R 2, r 1) cut by the plane x = 1.5, its two parts united again:
`Coincidence(SectorSide)`, predicate `ConicBendRead::Bend`, margin
−1.5e-14. The section is a fitted edge, in the plane that both caps lie
in. `reduce`'s vertex-on-plane section measures its bend there
(`reduce::read_on_plane` ← `sweep_direction` ← `sweep_and_settle`,
`crates/topo/src/boolean/reduce.rs:870`, raised at
`vertex_section.rs:454`), though the caps are glued and an edge of a
glued face lies on its partner's surface by the ratified rule (PR 10347).

A barrel cut through its axis stops at the same predicate
(`work/splice/a-loft-cut-in-two-does-not-unite-again.md`), probably at the
same reader: not traced.

Built in part (ii) of the lane for a ball cut by a rod
(`sectarms/a-fitted-edge-lies-on-its-glued-face`).

Done when the section reads the glue's record as the vertex-pair reader
does, and the torus's union builds at the torus's own volume at ε 1e-6,
1e-9 and 1e-12.

With PR 10706 and PR 10966 in, the union builds at 1e-9 and 1e-6 in both
orders, cut at 1.2, 1.5, 1.7, 2 and 2.6, at the torus's own volume
(`crates/sweep/tests/a_torus_cut_in_two_unites_again.rs`). What is left is the
least ε, 1.37e-12: every cut refuses `Coincidence(SectorSide)`, predicate
`EntersRead::Enters`, with margins of 2e-12 to 1e-11 m, inside the band.
