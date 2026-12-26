---
id: the-one-curve-readings-charge-reads-one-far-ellipse-as-two-curves
kind: issue
title: one_curve answers two curves of an ellipse and its twin where its rounding charge alone passes K·ε, and should refuse
status: open
opened: 2026-12-24
priority: P2
cost: M
parent: site-rounding-charges-owed-a-re-posing
---

`pose::one_curve` (`crates/geom-brep/src/curve_pair/pose.rs`) decides a
gap with `one_curve_gap`'s rounding charge added, and the charge grows
with the semi-axes. Past Kε it decides alone: the gap reads definite, and
the answer is "two curves", whatever the gap was. A reading whose rounding
passes the band has nothing to say of the pair, so it should refuse.

Measured at `one_curve` alone, at `f64`, ε = 1e-9 and K = 10
(2026-12-24, on `1cc86ea66c7`): an ellipse held on its arc
(`Ellipse::anchored`, semi-axes `a` and `0.3·a`) against the same numbers
held at its derived centre.

| `a`, m | gap, no charge | gap, charged | `one_curve` |
|---|---|---|---|
| 1e5 | 0 | 3.6e-10 | one |
| 1e7 | 0 | 3.6e-8 | two |
| 1e9 | 0 | 3.6e-6 | two |

The two are apart by the derived centre's rounding, which the computed gap
does not show, so 0 is not the true gap either. No body was built on such
a pair, and what a caller does with the answer was not traced.

An ellipse held on its arc is the way in: the session box asks its anchor
alone, and one held at its centre with such semi-axes is refused there. A
gap proven zero is not charged, so a pair that shares its stored numbers
over a box is out of this.

Done when a gap whose charge passes the band refuses, or when the re-posing
in the parent row takes the charge away.
