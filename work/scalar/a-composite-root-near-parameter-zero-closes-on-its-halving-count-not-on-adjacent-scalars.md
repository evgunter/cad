---
id: a-composite-root-near-parameter-zero-closes-on-its-halving-count-not-on-adjacent-scalars
kind: issue
title: A ring composite root near parameter 0 closes on its halving count, not on two adjacent f64s, and is a stretch to every reader of every candidate
status: closed
opened: 2026-12-13
priority: P1
parent: a-crossing-parameters-check-bounds-across-the-face-and-its-readers-decide-along-the-edge
closed: 2026-12-14
---


Found by the unit that reads a leg's section side at every candidate (`work/scalar/a-legs-section-side-of-a-searched-crossing-is-read-at-the-candidate-alone.md`), 2026-12-13, on PR 9147's head `4c9c76dfd`. MEASURED: a probe at the reader's refusal, over the `ci` profile of `geom-brep`, `topo` and `sweep`.

`crates/geom-brep/src/curve_face/composite/walk.rs` halves a crossing's bracket at most `BISECTIONS` (64) times, and its comment says the `f64` shadow closes on adjacent `f64`s first ("past the 53 an `f64` shadow can halve"). That holds only where the root is within a few binades of the piece's width. From a piece about `0.5` wide, 64 halvings leave `2⁻⁶⁵ ≈ 2.7·10⁻²⁰`, and `ulp(t)` is below that for `t < 2⁻¹¹` or so: a root nearer parameter 0 than that is bracketed by two scalars `2.7·10⁻²⁰` apart, which hold many scalars between them (about 270 000 at `t ≈ 5.7·10⁻¹⁰`).

`Place::decide_each` reads such a bracket as `Each::Stretch` (more than `EACH_SCALARS`), so at `f64` every reader of every candidate refuses it: `OnSurface::meet`'s section side (`MeetRefusal::Reach`, which `crates/topo/src/region.rs` `landings` reads as blocking the path on the edge), and `face_reading.rs`'s `joined_on_face`. In the `ci` profile the section-side reader refused 209 readings this way in four rows, all `f64`, all `Each::Stretch`, brackets between `5.7·10⁻¹⁰` and `5.7·10⁻⁵`, none of them two scalars reading different sides:

- `topo` `torus_region::tests::a_crossing_beside_a_spline_end_is_never_lost` (110)
- `topo` `sphere_region::sphere_region_spline_rows::a_crossing_beside_a_spline_arcs_end_is_never_lost` (42)
- `topo` `sphere_region::sphere_region_spline_rows::the_crossing_beside_a_spline_arcs_end_reaches_the_verdict` (41)
- `topo` `sphere_region::tests::a_crossing_beside_a_spline_end_is_never_lost` (16)

Each row accepts a path set aside, so each still passes; the paths those readings landed before are now blocked. The enclosure rows (`composite/enclosure_rows.rs`) assert adjacency at `f64` only on roots near the middle of `[0, 1]`.

What it needs: the halving loop closing on the shadow's adjacency wherever the root is (a count that covers the binades down to the root, or a loop ended by adjacency alone), and an enclosure row with a root near parameter 0. Until then the claim that a composite bracket is one or two scalars at `f64` (`Place::decide_each`'s doc, the `walk.rs` comment) holds only away from 0.

*2026-12-14, closed, measured on PR 9147's F1 head `ad27299cd` merged into PR 9176:* a probe at `OnSurface::meet`'s reach window over the `ci` profile of `geom-brep`, `topo` and `sweep` (11 031 passed) logged no reading outside the unit's own rows. The four `topo` rows that refused 209 readings at `4c9c76dfd` refuse none, and pass. 9147's fix pass closes its crossing on adjacent scalars wherever the root is (its fix 2), which this row asked for.
