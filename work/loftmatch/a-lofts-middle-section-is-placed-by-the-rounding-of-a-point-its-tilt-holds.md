---
id: a-lofts-middle-section-is-placed-by-the-rounding-of-a-point-its-tilt-holds
kind: issue
title: A loft through three sections places the middle one by the rounding of a control point that the tilt holds still
status: open
opened: 2026-12-30
priority: P0
cost: M
---


**What happens.** `chord_length_parameters` (`crates/sweep/src/skin.rs`)
averages each control row's chord shares. A row that does not move abstains,
and a row that moves only by rounding counts as moving, with that rounding's
ratios for its shares. The loft door writes a pinned *corner* as one stored
point, so its row abstains. A control point inside an arc is no corner: when
a circle is tilted about its tangent at a pinned corner, the arc's middle
control point lies on the axis, and its three placements part by an ulp. Its
row counts.

**Witness.** The unit circle tilted 0°, 30° and 60° about its tangent at the
corner at angle 0.4, `LoftMatch::InOrder`, v-degree 2, `f64`, ε 1e-9. Every
row that moves puts the middle section at `v = 1/2`.

| The circle's arcs | middle section at | volume | with 1/2 |
|---|---|---|---|
| two | 0.4196 | 3.296795 | 3.281890 |
| four | 0.4309 | 3.292817 | 3.281890 |

The parameters were solved from the built net. The volumes are the kernel's,
and an integral of the skin at those parameters meets them to 1e-7. So each
body is measured rightly and passes through its three sections, but one
circle spelled two ways gives two bodies, neither of them the one that
Eq. 10.8 means, and 0.5 % of the volume turns on an ulp. Two arcs at 0°, 75°
and 150° place it at 0.4215: 7.720243, against 7.568522 with 1/2.

**An author meets this with nothing pinned by hand**, which is why it is P0.
The witness is a plain `loft_body` of three circles, each placed by a
rotation about one tangent, and no refusal or note says that the middle one
is not where its chords put it.

**Related.** `loft-parameters-count-a-corner-the-body-pins-as-moving` is the
same count at a corner, in `loft_parameters` alone.
`a-pinned-arcs-control-points-part-by-an-ulp-beside-its-corner` is the same
control point as the contact reader meets it: a door that writes it as one
point where the motion holds it would answer both.

**Done when** the two spellings place the middle section at 1/2.
