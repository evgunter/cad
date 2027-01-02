---
id: a-rays-root-rounding-reaches-its-order-but-not-its-trim-test-or-the-blocking-arms
kind: issue
title: A ray's trim test and the partial arms' reach read a root as if it were exact
status: open
opened: 2026-10-31
priority: P3
cost: M
---


Found by FLUSH's `flush/aimed-ray-reach` (the aimed rays' reach and
re-centred ray × quadric roots). That branch reads each ray × wall,
sphere and cone root about the line's closest approach and gives it a
first-order rounding bound (`geom_brep::curve_face::line_quadric::Centred::roots`).
That bound is gone but on a cone, and the count's order does not rest on it
(the dated notes below). Two readers take a root as exact:

- **The trim test at a root.** `root_held` (`solid_contain.rs:4103`)
  places `q + d·t` against the face's region on the band alone. A ray
  that crosses a wall a little past its disc rung's zero has a root
  slack of about `u·r²/(2|d⊥|·√(2rε))`: about `10⁻⁹` m on a unit
  wall at ε = 1e-12. The hit point moves that far along the ray, near
  tangent to the wall, and a trim edge within that of it is decided
  with no allowance for it.
- **The partial arms' reach.** `bool_wall_outline_reach`
  (`solid_contain.rs:4575`) and `bool_cone_partial_reach`
  (`solid_contain.rs:4525`) decide `|q + d·t − anchor| − reach` with
  the root taken as exact. They only decide whether to block a ray, so
  an error here costs a ray rather than a verdict.
- **A premise the `Interval` lane can break.** `curved_edges.rs:182`
  decides `hi − lo` (the extremes of the passages along the ray) through
  `decide_magnitude`, whose premise is "nonnegative by construction".
  At `f64` it is: `hi` and `lo` are a max and a min of one set. At
  `Interval` its enclosure's lower bound is `hi.lo − lo.hi`, which goes
  below zero by the passages' widths, and past `−escalate` it panics.
  It was not reached.

Owed: re-pose each reader, or state for each why a root's error cannot move
its verdict. Decide `hi − lo`
signed, or clamp it at zero.

## 2026-12-11: the wall's, sphere's and plane's slack is gone (`oneround/line-foot`)

A wall's and a sphere's roots, and a plane's crossing, carry no slack
now: each is read on its pose's definite arm (the discriminant, the
plane's rate, each decided past the band first) from the line's datum,
and is taken as exact there (`[simple.conditioned]`, Ev on PR 8299). The
plane's advance is the start's offset read by `geom::plane_offset`
(compensated) over the decided rate. Left on this row: a cone's roots
keep their slack (`line_quadric::ConeCharge`, the apex's distance) and
the readers this row names still take a cone root as exact; the torus
roots' slack (`rounding_charge(|t|)`, deleted by `oneround/pads-deleted`);
and `curved_edges`' `hi − lo` premise at `Interval`, which is not a
rounding charge.

- 2026-12-24 — P3, cost M, where it had no band: latent, about a nanometre at a grazing root, and no wrong answer is known. DESIGN `[simple.conditioned]` rules out adding a charge, so the fix is to re-pose each reading, not to carry the slack further.
- 2026-12-27 — **PR 11880**: which of two crossings comes first is read off the carriers (`solid_contain/along.rs`), and the reach of a met edge's root reads its climb with no slope at the root, so both leave this row. Where a torus's root stands is `a-lines-root-on-a-thin-ring-is-placed-tens-of-epsilon-off-its-crossing`.

## 2027-01-02: a cone's slack is gone too

A line's roots against a cone are read beside the run and again at their own
place, and carry no slack (`a-line-against-a-cone-forms-its-quadratic-from-the-apex`).
An apex past the rounding reach is refused. So the readers this row names take
a cone root as exact for the reason they take a wall's.
