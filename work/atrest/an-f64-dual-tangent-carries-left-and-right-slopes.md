---
id: an-f64-dual-tangent-carries-left-and-right-slopes
kind: unit
title: An f64 Dual tangent carries left and right slopes, and a sensitivity reports both at a kink
status: open
opened: 2026-12-10
priority: P2
cost: H
refs: [link-lowest-on-freezes-its-candidates-so-a-dual-sensitivity-through-a-tie-drops-a-term]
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

## Merged from link-lowest-on-a-least-at-two-candidates-or-an-end-on-a-tie-reads-an-order-chosen-tangent

Three measured shapes in which `Link::lowest_on` reads one side, chosen
by candidate order. Each is a row this unit owes (values from PR 8797's
probe `r3_valuetie`, alike at 1e-6, 1e-9 and 1e-12):

- **A plateau whose ends move apart.** On a block's corner, a segment
  parallel to a face, one end moved along `z` and the other along
  `−z/2`: forward −0.5, backward 1.0. The Dual reads 1.0, and −0.5 with
  the ends swapped. `face_reads_edge`
  (`crates/editor-core/src/eval/measure.rs`) folds a line edge's two end
  readings the same way.
- **An end standing on a two-face tie.** On a 90° knife, an end in the
  bisector plane keeps the tie's tangent through the `on_segment` clamp:
  forward 0.919, backward 0.0354, and the Dual reads 0.0354.
- **A plateau tied only to rounding.** With the block turned (the
  `cone_oracle` row `where_the_least_has_two_sides_it_reads_one`,
  turn 2), the plateau's inner candidate reads an ulp below its ends,
  wins the fold and carries its own motion, −0.2: between the two sides
  and neither of them. Per-side `min` does not by itself settle this one,
  since the values are not equal.

## Today's tangent at contact can have the wrong sign (2026-12-25, from SCALAR)

Found by the review of PR 10940, alike on main before it and on its head.
The sites are the ones the last *Done when* item but one names, but what
they do today is worse than a kink's one side: it is a sign that neither
side has.

- **In a document:** a block and a prism ridge lying in its face, both
  turned by 1/9. The gap's differences are +1 forward and +1 backward, and
  `sensitivities` reports −1. Ten other turns read +1.
- **At the link:** of 400 turned corners, 48 read −1 for a segment lying in
  a face and moved off it at +1.
- **The cause:** `Link::wedge`'s `|n·(q − c)|` is differentiated where
  `n·(q − c)` is a rounding residue of about 1e-17, so the residue's sign
  is the tangent's. A row for it has to turn the block: at the turns whose
  residue is positive or zero the answer comes out right.
- **At an enclosure the tangent can miss the slope altogether.** DESIGN
  `[scalars]` says that at an `Interval` the tangent encloses the
  subdifferential, and here `Dual<Interval>`'s does not hold
  `Dual<f64>`'s: on 42 of 2,235 segments, alike before PR 10940.
  - 35 are at contact: the least's enclosure holds zero. In three of the
    four looked into, the segment starts within the band inside a face and
    leaves through it. The enclosure follows the unsigned distance through
    its zero at the crossing, whose rate is zero; `f64` takes the face's
    own motion. In the fourth it is the hull of both signs of a distance
    in band.
  - One to start from: the block's corner `x, y, z ≤ 0` (`cone_oracle`'s
    `corner(1.0)`) and the segment from `(−0.5, −0.4, −1e-11)` to
    `(−0.3, −0.6, 0.5)`, both ends moved along `+z`, at a band of 1e-9.
    `Dual<f64>` reads the value 0 at the rate 1, and steps of `±1e-6` along
    `z` move the value at that rate. `Dual<Interval>` reads
    `[−1.4e-15, 1.4e-15]`. Started on the face, or `2e-11` outside it, it
    reads `[1, 1]`.
  - The other 7 are not traced. At least two are thin knives whose `f64`
    value jumps under a step of 1e-6.
