---
id: a-transverse-pairs-shared-strip-inside-the-band-reads-a-same-side-interference
kind: issue
title: a transverse declared pair's side faces, sharing a strip thinner than the band, read as a same-side interference
status: open
opened: 2026-12-04
priority: P3
cost: M
---


Found by a review of the departure unit (`oneround/sector-departure`, PR 7942, reviewer r2's delta read, 2026-12-04); filed by that unit. Not measured further here.

`crates/topo/src/census.rs` row `census::tests::a_transverse_declared_pair_holds_no_crossing_its_edges_hug`, first pose (`sin α = 0.05`, `φ = ε/(2 sin α)`): `validate_pseudomanifold` reports `SameSideInterference { a: FaceKey(6v1), b: FaceKey(9v1) }`, "an interference fit, which no declaration can make valid". It does so on the merge base `5e2916dfd` and on the unit's head alike; the row now pins the pose's findings whole, this one with them.

The reviewer's arithmetic: the two faces lie in `x = −1` (the two blocks' end faces), and they share a strip `2e-8` wide by at most `5e-10` deep, inside the band. So a hard interference there is likely false: the pair is an in-band contact, which the at-rest reading's own split (`in_band_reading`: a positive shared area is `SameSideInterference`, an empty or in-band-thin one `ThinInBand`) would read as thin, and `an-aligned-in-band-pair-is-never-read-as-interference` is the neighbouring finding (the same reading, the other way).

Wanted: whether the strip the region door reads is the one the reviewer computed, and if so the pair read `ThinInBand` (or undecided), with the row's expectation moved by the change that fixes it.

- 2026-12-24 (tracker clean-up) — P3 M, unbanded before: a false refusal, on a strip thinner than the band.

## 2026-12-23: the pinned pose no longer reads it (LEVER, the corners unit)

The row's first pose now reads the end faces `ThinInBand`: the two corners
that stand `ε/2` off the other block's edge are decided contacts, their edges
together with it over the `2φ` both run, where the corner reading used to
escalate and the region door then answered `SameSideInterference`. The door's
own answer on a strip inside the band is not changed by that unit, so this
stays open for a pair that still reaches it.
