---
id: two-ends-that-are-one-vertex-are-read-against-each-other
kind: issue
title: The plane instance reads two ends that are one vertex against each other as numbers, so a boxed corner refuses
status: closed
opened: 2026-12-24
priority: P0
cost: M
closed: 2026-12-24
---

Found by the seg differential (`crates/profile/tests/common/plane_differential.rs`), `seg` being `profile::seg`'s pair reader.

**Measured**, ε 1e-9. A square whose corner is a box: `seg` decides every
pair, and `InOnePlane::in_sketch(..).meet` refuses 3 of the 4 adjacent pairs
from a half-width of 1e-6 up (`MeetRead::PairGap`, `CarrierRead::Gap`). At
1e-10 and under it decides.

The two spans' shared ends are one stored vertex. The instance has them as two
points and reads the gap between them, which over a box is as wide as the box.
`Span::joined` names a point for an end, and not that two ends are the same
one. `crates/geom-brep/README.md` ("Two curves") says that a holder that knows
two ends share a vertex says so.

`seg` is told by its caller (`SharedEnds`), so a boxed sketch that validates
today would refuse after
`profile-validation-reads-its-pairs-through-the-plane-instance`.

**Closes when** the holder can say that two ends are one vertex, their meeting
is then read without a distance, and `a_boxed_rectangle_validates` lists no
difference (its `KNOWN`).
