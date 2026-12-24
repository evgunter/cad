---
id: a-long-ellipses-image-is-read-too-wide-for-the-embedding-question-to-place-its-end
kind: issue
title: The ends of a cut nearly along a cylinder's axis are refused by the embedding question: the long ellipse's chart images are read up to 8.9e-9 m wide
status: open
opened: 2026-12-23
priority: P2
cost: H
---


Measured 2026-12-23 at ε = 1e-9 on a trial tree of `embedgate/gate`
(branch `embedgate/shared-edge-stops-probe`), whose at-rest gate asks the
embedding question.

`section_end_poses::a_section_ends_own_rounding_is_a_kernel_limitation`
(`crates/sweep/tests/section_end_poses.rs`) cuts the unit cylinder by planes
1e-6 to 3e-4 off its axis (`AXIAL`). At this ε a refusal of any kind but the
input's lets the test pass, so the test hides that the gate refuses some
of these cuts. They stop at `on_vertex` (`crates/topo/src/injective.rs`), where
two edges' ends at one vertex must be read within ε of each other. The gap
reads up to 1.05 to 12.8 ε, while the ends stand no more than 4.4e-10 m
from their vertex (their kept end pins).

**The gap is the reading's width.** The section is an ellipse with semi-axes
up to 9.5e5 m, where one rounding step is 1.2e-10 m. The widest readings of
its image at one parameter:

| image | width | from the coefficients' own widths | the rest |
|---|---|---|---|
| height on the cylinder | 2.1e-9 | 0 | 2.1e-9 |
| on the cutting plane | 8.9e-9 | 7.1e-9 | 1.8e-9 |

The split is an estimate, from the coefficients restated about the centre
(`ChartCurve::harmonic`). A tighter evaluation at the end alone could narrow
only the rest, so on the cutting plane it would not be enough. The plane's
images are as wide beside the ellipse's anchor as far from it. Which step
gives their coefficients that width is not traced.

**The cylinder's half is CONIC's open row**
`the-periodic-charts-certified-lane-reads-a-conics-harmonic-about-its-centre`:
the axial height is a `Channel::Free` about the ellipse's centre. The plane's
image is read from the point the conic stores (`Channel::Along`, PR 9159's
anchors), and is still this wide at an enclosure.

**What done is.** The gate reads these ends within ε, or refuses them as the
kernel's limitation in the words the test checks at 1e-12, and the test
asserts which at ε = 1e-9.
