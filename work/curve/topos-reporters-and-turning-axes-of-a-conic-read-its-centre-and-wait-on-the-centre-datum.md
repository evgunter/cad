---
id: topos-reporters-and-turning-axes-of-a-conic-read-its-centre-and-wait-on-the-centre-datum
kind: issue
title: topo's reporters of a conic and its section loops' turning axes read the centre frame, and wait on the Centre datum
status: open
opened: 2026-12-13
priority: P2
cost: M
---



Filed by `conic/poly-topo` (2026-12-13), which moved topo's readers of where a conic is onto the polynomial along a conic and the stored point. The functions below were on that unit's list (cut from `the-certified-lanes-harmonics-of-a-conic-are-formed-about-its-centre`) and are not readers of a position: each reads the centre as the datum PR 7523 calls `Centre` (a reporter into a centre-form format, or a mint of a new entity's datum), and `Centre` is built on no branch yet. Each keeps its `#[expect(clippy::disallowed_methods)]` naming this row until it can read `Centre` instead.

## Reporters (centre-form by their own definition)

- `crates/topo/src/readback.rs` `edge_pose`: the public `Pose` of an ellipse edge is its centre frame; on an arc-held ellipse that is the derived centre.
- `crates/topo/src/splitting/section.rs` `plane_section`: the public `SectionEdge::Arc { center, a, b, .. }` charts a section conic in centre form (`conic.frame().origin()` and `Conic::semi_axis_vectors`, which also leaves the trait in the end state).

## Mints of a datum

- `crates/topo/src/boolean/join.rs` `germ_section_loops` and `pk_section`: `SectionLoops::conic(frame.axis_line())`, a section loop's turning axis, which PR 7523 names in `Centre`'s caller list. Its readers decide on it: the rotational-sense facing test (`rotational_sense`, `Turn`), and `bool_connect`'s one-site antipode, `lp.axis.origin + (lp.axis.origin − p)`, a centre restated without the doors (a reach ball, ungated).
- `crates/topo/src/census/depth_gap.rs` `read_under`: a boundary conic's axis line proposed as a depth site. Any line is a valid site; what a far one costs is depths of its own size, which round past the band once the conic passes the edge certificate's size limit (`depth_gap`'s `a_far_axis_clears_rightly_up_to_the_size_limit`: right up to the limit at both ε, wrong past it, as the arc-cover row's probe B measured). Charging those depths their rounding is what `[simple.conditioned]` rules out; the read is `Centre::axis_line`'s, and what a far site does past the limit goes with lifting the limit.
- `crates/topo/src/ring_path.rs` `path_parity`'s meridian-crest arm: a meridian circle's stored centre, the point the crest's plane is minted through and its radial `ê` decided from (`split_ring_path_crest_radial`). `path_resolution` lists the stored circle centres among the terms a path's readings are charged the spread of, because those readings (this arm, `coplanar_apart`, `misses_in_plane`) still read them.
- `crates/topo/src/injective.rs` `planes_through` and `arc_plane`: the pencil's plane through a conic shared edge, `Psi::Linear { n, q }` with `q` the conic's centre at `Interval` (an enclosure of the derived centre on an arc-held ellipse, sound), and two rims' planes merged by `one_plane` where the two centres are one exact value; a circle's sphere centred on its axis. A point of the arc as `q` is sound at `Interval` too, but merges no two rims, which list their shared plane's zero on each other's cells today. Not decided here.

## Not this row's

`ring_path.rs` `misses_in_plane`'s one-circle test (two centres' distance) and `coplanar_apart` beside it compare two conics: `two-conics-are-compared-through-three-doors`.

- 2026-12-18 (`sectcone/plane-cone-on-the-value`): `pk_section` is gone;
  `germ_section_loops` no longer mints a plane × cone loop axis (the pair
  rides the carried lane).

- 2026-12-21 (SECTCONE U4, `sectcone/turn-lane-retires`): `germ_section_loops` and its `SectionLoop` turning axis are gone from `topo` `join.rs`, with `rotational_sense` and `Turn`: a germ along a conic edge is ordered by its foot on the edge's carrier (`join::edge_facing`), and the one-site loop's antipode is the carrier's point half a period on from the site's foot, not `c + (c − p)`. `join.rs` reads no conic centre now (`scripts/gates/conic-centre-datum.counts` loses its line).
