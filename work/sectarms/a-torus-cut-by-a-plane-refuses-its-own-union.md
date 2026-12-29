---
id: a-torus-cut-by-a-plane-refuses-its-own-union
kind: issue
title: A torus cut by a plane off its axis refuses the union of its two parts: a corner measures an edge the glue decided
status: closed
opened: 2026-12-24
closed: 2026-12-29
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
(`work/sectarms/a-loft-cut-in-two-does-not-unite-again.md`), probably at the
same reader: not traced.

Built in part (ii) of the lane for a ball cut by a rod
(`sectarms/a-fitted-edge-lies-on-its-glued-face`).

Done when the section reads the glue's record as the vertex-pair reader
does, and the torus's union builds at the torus's own volume at ε 1e-6,
1e-9 and 1e-12.

## Read 2026-12-26 (nothing run)

Does the vertex-on-plane section still measure an edge the glue decided? By
reading, not at this reader: `vertex_on_plane`
(`crates/topo/src/boolean/reduce.rs`), which `read_on_plane` calls, asks
`vertex_on_shared_carrier` first and answers `Zero` by the glue
(`OnFace::Glue`) before any section or bend is read.

- That agrees with
  `work/sectarms/a-cut-torus-united-with-its-other-half-finds-no-ray-to-read-its-face.md`,
  which says that the stop at `ConicBendRead::Bend` went with PR 10706 and
  records the later ones, at `x = 1.5` too (`SeamUnspanned`).
- So the first half of "Done when" is likely met. The second, the union
  building at three ε, is that row's own "Done when", and the two rows likely
  track one remaining defect. The later stop is in `describe_edges`.

## Built but for the least ε

With PR 10706 and `contact_held`'s reading of one surface on both sides in,
the union builds at 1e-9 and 1e-6 in both
orders, cut at 1.2, 1.5, 1.7, 2 and 2.6, at the torus's own volume
(`crates/sweep/tests/a_torus_cut_in_two_unites_again.rs`). What is left is the
least ε, 1.37e-12: every cut refuses `Coincidence(SectorSide)`, predicate
`EntersRead::Enters`, with margins of 2e-12 to 1e-11 m, inside the band.
PR 10907 lays a recorded edge in its own faces' planes, and does not cure that:
with it in, all ten unions refuse the same way. The cause is
`two-copies-of-one-cut-edge-are-measured-as-sector-bounds`: the edge's two
copies leave the corner along one direction, and `charged_side`
(`crates/topo/src/boolean/sectors.rs`) reads it off another spelling of the
curve than the corner's star did, up to 7e-12 away.

## Closed 2026-12-29: the union builds at the least ε too

Since PR 11224 (merge `2db5e2c2fe7`), which fits a section with only the spans
it needs, the union builds at 1.37e-12 as well. At its first parent every
union measured (cuts 1.5, 1.7 and 2, both orders) refused `SectorSide`; at the
merge every one builds, as it did just before PRs 10868 and 10966.
`crates/sweep/tests/a_torus_cut_in_two_unites_again.rs` holds the body at every
ε, at five cuts in both orders: 6 vertices, 12 edges, 6 faces, and `4π²` within
the reading's pad. Off the tree, each body also passed tier 3 and meshed.

The reading that refused is not changed. A cut at `x = 2.3` still stops at it at
1.37e-12, and `two-copies-of-one-cut-edge-are-measured-as-sector-bounds` (P0)
holds that.
