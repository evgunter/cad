---
id: split-coplanar-row-levers-a-tilt-at-the-euclidean-reach-not-its-support
kind: issue
title: The split's coplanarity row levers a face's tilt at its Euclidean reach, not its support across the tilt, and decides it apart from the vertex's height
status: open
opened: 2026-10-08
priority: P2
cost: M
---

Found by TANG's span-bounded conic reach (PR 4292's differential).

## What

`splitting::rules::apply_rule_a` decides `split_sector_coplanar` on `Margin::levered(|n_face × n_SP|, face_extent)`, the tilt levered at the face's Euclidean reach from the base vertex. A tilt about a hinge line through the vertex moves a point of the face by the tilt times the point's distance from that HINGE, not from the vertex. Every point's distance from the hinge is at most its distance from the vertex, so the margin is sound but loose, by up to the whole reach for a face lying along the hinge.

**Evidence.** `crates/geom-brep/tests/span_reach_differential.rs`, plane sector family (10,000 annular sectors, each tilted about a random line through a corner):
- "tilted" (definitely not coplanar) is served where the face's farthest displacement off the tilted plane is in the band 572 times on head and 2,320 on main;
- every head serving is one main also serves;
- what head gave up is main's whole-turn conic over-statement; what is left is this row's own measure.

## The shape of a fix

Lever the tilt at the face's support across the hinge: the largest `|(x − base)·(n_SP − n_face)|` over the boundary, one edge at a time (`geom_brep::Reach::range_along` takes any direction). On a plane face a linear function peaks on the boundary. That is the displacement itself, so the row escalates only where the face really stands in the band.

## Slate triage (2026-10-26, CLEAVE)

- Re-banded P3 → P2: a tilt levered at the Euclidean reach, not the support across its hinge: interval and error propagation, P2 by `work/README.md` Priority.
- Moved to HONEPAIR (`work/honepair/`) by `git mv`, id and body unchanged: the P2 track opened for one verdict decided on one margin at its own reach: rows that decide two margins one at a time, compose two readings, or lever a reading at the wrong extent. CLEAVE measured 270.5 budget points against 30 and split on its priority seam (Ev, in chat, 2026-10-26).

Moved from HONEPAIR to HONE on 2026-11-20, by `git mv`, when HONEPAIR merged into HONE: HONEPAIR held no P0 or P1 row, so no sitting would dispatch it on its own (`work/README.md`, Track size), and its charter is one HONE carries.

## Where it is now (2026-12-24, tracker clean-up)

The reading moved out of `splitting::rules::apply_rule_a`: it is `splitting::parallel_face::face_alignment`, read through `rules.rs` `goes_with_its_material`, under `SplitFaceRead::Coplanar`. The lever is still the reach. `work/lever/a-definite-sign-over-a-face-is-levered-past-its-displacement-arm` is reworking the same door, so read what it lands first.

## Merged from `split-sector-coplanar-tilt-beside-side-reads` (2026-12-24, tracker clean-up)

The same margin is decided beside the vertex's height, which an earlier side row read on its own. Trace whether the two, each just inside the band, reach a served split verdict; if so, decide their sum. The face's support, measured from the plane and not from the vertex, is that sum in one reading.

## Read 2026-12-26 (nothing run)

`splitting::parallel_face::face_alignment` now decides the sine twice:
"parallel" must read zero at `FaceReach::above`, "oblique" must read past
the band at `FaceReach::below`, and anything between escalates, the two
readings' disagreement as `SplitFaceRead::CoplanarStraddle`. Both levers
are still a reach from the vertex, so the looseness this row reports
stands. The doc on `FaceAlignment::Oblique` states it: a face long along
the turn's axis reads oblique with every point within the band of the
plane. So a support lever has to replace both bounds, not one.
