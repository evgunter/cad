---
id: an-f64-dual-tangent-carries-left-and-right-slopes
kind: unit
title: An f64 Dual tangent carries left and right slopes, and a sensitivity reports both at a kink
status: parked
opened: 2026-12-10
priority: P2
cost: H
blocked_on: [link-lowest-on-freezes-its-candidates-so-a-dual-sensitivity-through-a-tie-drops-a-term]
---


Ruled on #8890 (`a-dual-min-or-max-at-an-exact-tie-takes-its-tangent-by-argument-order`): DESIGN `[scalars]` now says an f64 `Dual` tangent is two lanes, the left and right one-sided slopes, carried by the same rule; `min`/`max` at an exact value tie take the lesser/greater per lane, whatever the argument order; ±0 ties; an unknown tangent on a tied argument leaves that lane unknown; a jump is non-finite on its side; `abs` at 0 is (−|left|, |right|). `Dual<Interval>` keeps its hull. The code still carries one tangent with "ties keep self" (`crates/geom-core/src/dual.rs` `min_deriv`/`max_deriv`, `abs_sign_factor`).

The two designers' sections on #8890 carry the rules, the cost estimate and the edit surface. They left four points for this unit to settle, each by measurement or by the reviewer:
- the stackup's report shape: one `Derivative { left, right }`, or a separate `Kink` arm;
- `sqrt` at exactly 0 on a side where its argument rises: +∞, or non-finite;
- the cost: untimed, estimated at +4% to +50% of a sensitivity pass;
- whether any tangent lift through a solve kinks in its unknown (`geom-brep` `curve_face/store.rs`, the mate solve's `SolveScalar for Dual`).

## Done when

- An audit of `geom-brep`'s generic `Dual` users finds every site that relies on a tie keeping its first argument's tangent, and each is fixed or noted.
- A timed stackup pass, before and after, gives the cost. The PR body reports it.
- `geom_core::dual`'s f64 tangent carries two lanes with the ruled rules. The tests that pin "ties keep self" are re-baselined (`dual.rs` `min_max_ties_keep_self_and_derivative_follows`, `review_m0_pr5::f64_kink_semantics`).
- The stackup reports both sides at a kink, and `TangentDegraded` is per side.
- `Link::lowest_on`'s order picks (from #8797) become plain `min`/`max` folds, and `face_reads_edge` reads order-free.
- With 4+ admissible values (pyramid apex, block corner on a diagonal), both lanes read the true one-sided slopes. The rows come from #8797.
- In the same change, every link site that builds a signed distance as a magnitude and re-signs it computes the signed value directly. That covers `Link::wedge`'s `plane = m.dot(q - c).abs()` and `crossing`'s `±oq.abs()` in `crates/topo/src/link.rs`, plus whatever a sweep for other such sites finds. Under the uniform `abs` rule these would report a kink at exact contact that the geometry does not have.

Follow-ons get their own rows: jumps (`select_le_zero`, `copysign`, `floor`), and a norm at zero as its own operation.
