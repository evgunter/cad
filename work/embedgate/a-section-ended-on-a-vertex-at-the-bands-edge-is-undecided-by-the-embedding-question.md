---
id: a-section-ended-on-a-vertex-at-the-bands-edge-is-undecided-by-the-embedding-question
kind: issue
title: A section ended on a vertex exactly epsilon off it is undecided by the embedding question, and its test admits only a build or the input's lever
status: open
opened: 2026-12-23
priority: P3
cost: E
---


Measured 2026-12-23 at ε = 1e-9 on a trial tree of `embedgate/gate`
(branch `embedgate/shared-edge-stops-probe`), whose at-rest gate asks the
embedding question.

`section_end_poses::a_section_end_reads_the_same_wherever_the_part_sits`
(`crates/sweep/tests/section_end_poses.rs`) cuts the unit cylinder, moved
`x0` along x, by the plane through `(x0 + 1, 0, d)` tilted 1e-3 off square.
At `d = −ε` the gate refuses the split's result `Uncertified`, at the
departure arm, the two cylinder walls across the seam line they share. The
corner that stops it is the seam vertex, where the section arcs meet the seam.

**Every placement answers alike.** The refusal is the same at all five `x0`
(0, 30, 123, 900 and −500 m). At `d = +ε` the gate refuses none of them. So
the test's own claim, that the reading does not depend on where the part
sits, holds.

**The test puts the end there.** No march or root search stops short:

- The section passes the seam vertex at height `d` on its ruling, and
  `|d| = ε` exactly (the file's `BAND_EDGE`: "the band's edge, so the verdict
  rides on the last bits").
- `classify_vertices_margined` (`crates/topo/src/splitting/classify.rs`)
  decides the vertex Zero off the plane, and the section ends at the operand's
  own vertex, unmoved. `SectionConic::param` (`crates/topo/src/chord_join.rs`)
  reads the end's parameter by projecting the vertex onto the conic.
- The arcs' end pins there are 0.9999999997 ε, and the seam line's is 0. The
  question's enclosure of the gap (`on_vertex`,
  `crates/topo/src/injective.rs`) reaches 1.0000000001 ε.

Ending nearer is not worth it. The section's nearest point is about
`ε(1 − 5e-7)` from the vertex, and moving the vertex would change an
operand's cell. Reading the kept pins does not decide it either: 3e-19 m is
left under ε, less than any enclosure's width here, and a pin kept at `f64`
counts the whole band (`Recorded::count`).

**What done is.** When the gate asks the question, the row's `|d| = ε` arm
admits this typed refusal beside the build and the input's lever, naming its
kind and its corner, and nothing else. An undecided answer is honest there.
The arm at `3ε` and the lever's moves stay as they are. If some placements
build and others refuse, the test's own claim is failing, and this row is
P2.
