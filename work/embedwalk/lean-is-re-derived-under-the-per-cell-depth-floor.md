---
id: lean-is-re-derived-under-the-per-cell-depth-floor
kind: issue
title: LEAN's justification (1.5 reaches the depth floor on the holed plate at 1e-6) no longer holds on main or under the per-cell floor; re-derive LEAN
status: open
opened: 2026-12-10
priority: P3
cost: M
---


Filed by EMBEDCONE (PR 8930, the per-cell depth floor).

`LEAN`'s doc (`crates/topo/src/clearance.rs`, `const LEAN`) says 2 was
chosen as the smallest value holding the holed plate's `f64` legs at
`1e-6`, with 1.5 reaching the depth floor there. That claim is false on
main already, and false under the per-cell floor.

These rows pass at ε `1e-6` in every case measured, hosted `probe.yml`:
- `a_hole_a_millimetre_from_a_fillet_strip_is_embedded_in_every_pose` (the
  lower guard);
- `a_notched_rod_holds_across_its_reflex_corners_in_every_pose` and
  `a_cone_cut_out_through_its_base_is_embedded_by_its_line_corner_at_the_rim`
  (the upper guards).

| `LEAN` | tree | run | holed plate | notched rod | cone cut out |
|---|---|---|---|---|---|
| 1.5 | main `e64620a035` | 48660951003 | 45.4 s | 9.0 s | 43.3 s |
| 2 | main `e64620a035` | 48661072721 | 42.5 s | 11.5 s | 44.6 s |
| 1.0 | per-cell floor | 48671303146 | 58.2 s | 14.4 s | 50.9 s |
| 1.5 | per-cell floor | 48668984609 | 41.3 s | 9.8 s | 38.1 s |
| 2 | per-cell floor | 48669027520 | 44.2 s | 11.6 s | 42.6 s |

At the default ε, 1.5 under the per-cell floor also passes (48671313676).

So nothing measured bounds `LEAN` from below, and the "too much lean"
side was not re-measured. PR 8930 corrects the doc's sentence to these
numbers and changes nothing else about `LEAN`.

**What closes it:** `LEAN` re-derived, with a row that fails one step
below the value chosen (or `LEAN` retired), and its doc saying which.
