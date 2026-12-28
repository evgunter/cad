---
id: the-witness-limbs-and-the-touch-derive-the-same-two-distances-each-for-itself
kind: issue
title: The witness limbs and the touch read one circle's two distances each for itself, and a limb can refuse what their sum has proved
status: open
opened: 2026-12-27
priority: P3
cost: M
---

**A tangent edge's circle is measured against each of its two surfaces twice over a box.** The
witness limb of each surface runs first (`crates/geom-brep/src/edge_nurbs.rs:2879`), and reads a
coaxial circle by `within_band::closed_form_lies` (`crates/geom-brep/src/within_band.rs:264`) or
its own enclosure. Then the touch reads the sum of the two distances
(`edge_nurbs.rs:2920`, `circle_distance::upper`, `crates/geom-brep/src/circle_distance.rs:71`).

**A sum within ε proves both limbs**, for neither distance is more than the sum. But the limbs
are asked first, each on its own enclosure, so an edge can refuse at a limb though the sum has
the answer. On drawn rims that part by a fraction of ε over wide boxes, 7 of 19 cones' rims and
1 of 20 cylinders' had one limb undecided and the touch shown (the review of PR 11740). No
document is known to meet it.

**One reading of the two distances that the limbs and the touch both use would answer both.** A
limb still has to speak where the sum is silent: a carrier with no closed form, two distances
each within ε whose sum is not, and a decided miss, which it names by its side.

**Closes when** no rim whose two closed distances sum within ε refuses at a witness limb, held by
the drawn row of `crates/geom-brep/tests/a_touch_is_shown_by_its_two_distances.rs` reading the
limbs too.
