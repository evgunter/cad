---
id: conic-plane-root-at-an-arc-end-reads-the-minor-meter
kind: issue
title: A conic root near an arc end is read against the span at the minor semi-axis, so a steep ellipse's crossing is dropped as an endpoint
status: closed
opened: 2026-10-08
closed: 2026-12-24
priority: P2
cost: M
---


Found by CONTACT-12's review (the census twin is fixed there, on branch
`contact/12-ef-crossing-cuts`).

`crates/geom-brep/src/curve_face/plane_crossing.rs` `span_roots` (the span half of
`conic_plane_meet`, which `plane_crossing_lane` serves to the splitting
lane and to `boolean/reduce.rs`) reads each conic root against the
edge's span through `plane_crossing_root_in_span`. It meters the gap as
`Margin::metered(t − t₀, InfSpeed(min(|s_u|, |s_v|)))`. Its Zero arm
treats the root as "at an endpoint vertex (already swept), nothing to
insert". On an ellipse, though, a Zero bounds only `Δt·minor ≤ ε`, and
the root can lie up to `(major/minor)·ε` from the end along the arc.
That end vertex is then read definitely off the plane by
`split_vertex_side`, so the crossing is neither swept nor inserted.

Witness shape (measured on the census twin): the cylinder
`x² + y² = 0.01` cut by the plane `z = 20x` gives an ellipse with
semi-axes `√4.01` and `0.1`. An arc that ends `8ε` in parameter short of
where it meets the plane crosses it `0.8ε` from the end by the minor
meter and `16ε` from it along the arc.

The census twin no longer reads the parameter: it places each carrier
root on the arc with `LoopEdge::contact` (metres along the carrier).
That needs a `ConicArc`, which this lane does not hold. The fix here is
either that, or metering the interiority by an arc-length bound that
is sound in both directions. Unverified in the splitting lane itself:
no splitting row was written.

## Slate triage (2026-10-26, CLEAVE)

- Banded P2: the root's gap metered by the minor axis, not arc length: interval and error propagation, P2 by `work/README.md` Priority.
- Priced `M`, the effort the body describes.
- Moved to HONE (`work/hone/`) by `git mv`, id and body unchanged: whose charter is the split and boolean lane's P2 margins. CLEAVE measured 270.5 budget points against 30 and split on its priority seam (Ev, in chat, 2026-10-26).

## Closed (2026-12-24, tracker clean-up): fixed

`span_roots` and `plane_crossing_root_in_span` are gone. A root is placed against a span end by the chord to that end, pinned by `a_crossing_near_a_fast_end_is_placed_by_its_chord` (`crates/geom-brep/src/curve_face/plane_crossing.rs`).
