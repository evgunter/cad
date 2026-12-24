---
id: placement-reads-no-trim-error-on-a-moved-body-or-at-sym-or-probe
kind: issue
title: "A face on a spindle sheet, or on a spline with a collapsed side, is placed at the band, whatever error its trims carry"
status: closed
opened: 2026-12-20
closed: 2026-12-24
priority: P2
cost: M
---

**What is left** is the third case below: a face on a spindle sheet or on a spline with a collapsed side. The first two, a moved body and `Sym` or `Probe`, are mended ("Built", below); this file's name is theirs. The two sections on the rest ask below are about those two, so what is left is P2: no body is known to refuse for it.

Found by the review of PR 9642 (`placement-decides-at-the-trims-certified-error-in-both-steps`). Not fixed there: the PR's scope is the bodies where the edge's locus and the face's carrier match by value.

**What happened in the first two cases.** `crates/topo/src/cell_region.rs` `StopError::of` read an edge's locus bound only where the face's carrier is one of the locus's pair by content (`shares_content_by(surface, T::same_value)`). Two cases failed that gate on a valid edge:
- **A moved body.** `crates/geom-brep/src/certify.rs` `EdgeCurve::carried` (`:4243`) keeps the certificate's locus on its own support, the carrier and surfaces before the move ("check 6 reads it only where that support is the image's by value"). After an isometry, the face's carrier is the image's, so the gate compared the moved plane against the unmoved one bit for bit and failed.
- **Sym and Probe.** `Real::same_value` answers `false` by default (`crates/geom-core/src/real.rs:416`), and `Sym` (`crates/geom-core/src/sym.rs:5509`) and `Probe` (`crates/geom-core/src/k_stats.rs:2904`) keep that answer on purpose, since a read would drop their decision record. So no locus was ever read there.

**The direction was safe.** Every such stop read `StopError::Band`, and the face's centre was placed at the band.

## It refuses a valid moved body once the rest ask is wired (2026-12-23)

On the coaxial seam's `A ∪ B`, turned or mirrored, every stop of the torus face reads the bare band. A piece of an edge leaving that face at a sine near a half stands `c` from the vertex and about `c/2` off the face, so it clears the vertex by `K·ε` only past `c = 2e-8`, while the vertex's own stratum ends at 1.1e-8. The head stops between, and the valid body is refused. The trace, and the second gap that holds the same two poses, are in `a-head-stops-at-its-vertex-on-a-carrier-whose-chart-has-a-singular-point`.

## A third case: spindle sheets and collapsed splines

A face on a spindle sheet, or on a spline with a collapsed side, is placed at the verdict band whatever its trims carry (`placed_at_the_band`, `crates/topo/src/cell_region.rs`). A sphere, a ring torus and a cone are placed at their trim's error, pinned by `a_face_is_placed_at_its_trims_error_whatever_its_charts_singular_points`.

## The first two blocked the rest ask's wiring (2026-12-23)

With the rest ask wired
(`embed/rest-ask-wired`), a valid body moved by a rigid motion refuses
where a rest starts beside a plane face's trim.
- `sweep::all`'s
  `a_reflex_corner_on_a_cells_side::the_vertex_on_the_box_face_is_embedded_at_f64`,
  turned: a circle edge of radius 0.5 against a plane face trimmed by a
  circle of radius 2.4, `RunCuts`. At the rest's start (closed form) the
  face is 1.09999992e-8 off, its plane 8.7999995e-9, and the foot 6.6e-9
  outside the trim. Its stops read the band, so no reading places the foot,
  and the cells up to a band outside the trim stay undecided at every size:
  3839 pairs about 1e-10 across at 4096 cuts, beside the vertex.
- A straight edge against a turned cut cone's cap: `AtBand`, 8.4 s. As
  built the same body is `Embedded` in 0.5 s.

## Built (2026-12-23, `embed/moved-trim-bound`): the first two cases

`EdgeErrors::of` (`crates/topo/src/cell_region.rs`) reads the certificate where the edge and the face are its support, value for value (`LocusCertificate::reads`): the carrier, its parameters, the surfaces and the band. Where they are not, it derives the bound for this edge and this face: the edge certificate's own reading of one operand (`geom_brep::edge_operand`), at `Interval`, over the brackets of the two as they are stored (`[topology.tiers]`: a certificate is read where its support is bit-identical and derived where it is not).

- **The error is a distance.** On a sphere, a cylinder or a torus the reading can be of the surface's residual, which is less than the distance on the inner side. `geom_brep::distance_within` turns the band's zero into the distance it allows, `ε·r/(r − ε)`, on both arms. At a radius of `12ε` that is `1.09ε`; at a radius of 1 it adds `ε²`.
- **Nothing is carried through the move**, so nothing rests on the map. An isometry does not keep distances exactly at `f64`: the carrier and the surface are rounded apart, by more the farther out they go. That rounding is in the reading. Far enough out that it is wider than ε, the stops read the band.
- **A map that parted the edge from the face** leaves nothing to read. A face re-charted `1.5ε` off its edges' plane reads the band; one `0.3ε` off reads ε, which its edges are within.
- **The vertices' distances from the edge's ends** are measured the same way, in place of `max_residual`.
- `Sym` and the probe answer that no two values are the same, so they derive too, from their brackets.

**Cost.** One reading, at opt level 1 on one shared 4-core box (24 distinct edges, three runs; nothing re-takes it). *Cold* is the first reading of that edge against that face on a thread, *warm* a repeat while limb 2's round memo holds it:

| carrier × surface | within, cold / warm | gap (1.5ε), cold / warm | past (30ε), cold / warm |
|---|---|---|---|
| line × plane | 25–38 / 14–22 µs | 40–63 / 16–21 µs | 5–14 / 5 µs |
| line × cylinder | 32–38 / 20–27 µs | 48–57 / 21 µs | 7 / 7 µs |
| circle × plane | 5–7 / 5–6 µs | 1.9–2.0 ms / 33 µs | 14 / 13 µs |
| circle × cylinder | 14 / 13 µs | 2.3 ms / 49–54 µs | 24–27 / 22–23 µs |
| ellipse × plane | 6 / 5 µs | 2.1–2.3 ms / 32 µs | 15 / 13 µs |
| ellipse × cylinder | 14–29 / 13 µs | 2.4–2.5 ms / 49–53 µs | 23–25 / 23–24 µs |

A face's trims are lifted once per question the face appears in, and held for every cell and set that question asks of it; the next question lifts them again, warm. A turned cube's 24 readings take 0.9 to 1.6 ms in all where they are within, and 1.8 to 2.7 ms in the gap. A conic in the gap is `a-conic-trim-in-the-bands-gap-costs-two-milliseconds-to-read`.

**Review tier: dual, letter M** (EMBED orchestrator, 2026-12-23, before any draw): a mistake is a silent wrong verdict on a short argument.

## Closed (2026-12-24, tracker clean-up): merged into `a-spindle-sheets-stations-are-placed-at-the-band-so-a-steep-head-from-its-corner-stops-inside-it` and `a-spline-chart-with-a-collapsed-side-is-placed-at-the-band-for-no-known-reason`

Its first two cases, a moved body and the scalars `Sym` and `Probe`, are built (above). What was left was the third, and those two rows hold it: the first a spindle sheet, the second a spline with a collapsed side.
