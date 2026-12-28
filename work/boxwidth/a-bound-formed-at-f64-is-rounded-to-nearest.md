---
id: a-bound-formed-at-f64-is-rounded-to-nearest
kind: issue
title: Twelve places form a bound at f64, to nearest, and hand it on as one
status: open
opened: 2026-12-28
priority: P1
cost: M
refs: [an-edges-pieces-tile-its-span]
---

An enclosure's ends, or an upper or a lower bound read off one, are added to or multiplied at `f64`, which rounds to
nearest, and the result is used as a bound again. It can so stand half an ulp inside what it bounds. Nothing beside
it says that the rounding is covered. `an-edges-pieces-tile-its-span` was one such place, and it missed.

Found by a scan for `f64` arithmetic on the way into an interval (2026-12-28). **Each is read, not run**: nobody has
shown one to miss. A place where any `f64` will do (a middle to read about, a direction, a preconditioner, a cut) is
no bound, and is left out. In the order of what they can reach:

1. `crates/geom-brep/src/props/quad/net.rs`, `widen`: `lo - pad` and `hi + pad`, by which every area lane adds its
   honesty pads; and the pads themselves, products and sums at `f64` (`trimmed.rs`: `widen(total, ..)`, `mismatch`,
   `vertex_pad`, `lune_f`, the images' strips; `p_bound` in `patch.rs`, `rational.rs` and `trimmed.rs`). *Too
   narrow, on either side.*
2. `crates/topo/src/injective.rs`, `centred`: the half spans `x.1 - xm` that a rate is multiplied by. *Too narrow,
   on either side.*
3. `crates/topo/src/boxes.rs`, `centred_box`: `c ± r`, then padded, and the pad's own step outward may cover it;
   `crates/sweep/src/blend/reach.rs`, a piece's cell `m ± r`, which has no pad; `crates/topo/src/boolean/glue.rs`,
   `reach`, a farthest distance plus the sweep's pad. *A box or a reach too small.*
4. `crates/geom-brep/src/offset_meters.rs`, `gap`: a cell's hull, `lo + min(s*d, 0)`. *Its distance too great.*
5. `crates/geom-brep/src/props/quad/trimmed.rs`, `lune_area`: `along * across`, along a direction that is not quite
   a unit. *Too small.*
6. `crates/geom-brep/src/offset_fit.rs`, `e_floor`: `|d| - dist` as a lower bound. *Too great.*
7. `crates/geom-brep/src/pair_section/spline_implicit/faces.rs`, a flattened net's `pad`, and
   `crates/geom-brep/src/pair_section/cells.rs`, `clears`'s `cut`. *Too small.*
8. `crates/topo/src/boolean/reduce.rs`, `junction_side`: `1/6` as the `f64` under it, in a lower bound of a sine.
   *The lead reads high, by 1e-17 of itself.*
9. `crates/geom-brep/src/extent/near_run.rs`, `turned_span`: a span's ends less whole periods. *Either way, along
   the curve.*
10. `crates/geom/src/surfaces/screw_fit/bend.rs`, `slack`: two upper bounds added. *Too small.*
11. `crates/geom-brep/src/props/quad/rotational.rs`, `end_slack`: `length / span`, then times a half width. *Too
    small.*
12. `crates/geom-brep/src/props/quad/green.rs`, `bspline_green_integral`: the whole of the fault that the edge's rule
    had. Tests alone call it. *Either way.*

*Done when* each has been drawn against an exact oracle (whole numbers or rationals, as
`a_rim_and_a_helix_hold_their_exact_integrals` does it), and either shown to be covered, with what covers it said
beside it, or cured by reading the sum or the product as an enclosure (`interval::add_up`, `certified_hi` of an
interval's product), with the draw as its row.
