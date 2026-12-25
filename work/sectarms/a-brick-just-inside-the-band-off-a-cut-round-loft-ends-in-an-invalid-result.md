---
id: a-brick-just-inside-the-band-off-a-cut-round-loft-ends-in-an-invalid-result
kind: issue
title: A brick 0.9 zeros off a cut round loft's face is refused as ResultInvalid, since one half-edge of the result has no pcurve
status: open
opened: 2026-12-25
priority: P1
cost: M
---

Found by the review of PR 10867.

## Witness

The round loft of `crates/sweep/tests/a_brick_through_what_a_cut_took_from_a_loft.rs`,
kept at `x ≤ 0.3`, united with the brick `[(0.3 + d, 1.3), (0.5, 2), (0.5, 1.5)]`
or `[(0.3 + d, 2), (0.5, 2), (0.5, 1.5)]` at `d = ±0.9 ε`, both orders:

```text
ResultInvalid { findings: [Pcurve MissingCache,
  Pcurve Escalated { margin 1.09e-9, band 1e-9/1e-8, PcurveJointRead::Continuity } x3] }
```

which stands `Err(Aborts)`. No body is wrong. Before PR 10867 the same pose
refused `CarryRefused { DivisionUnread }`, a typed limit.

At ε 1e-9, by `d` in zeros: 0, 0.3, 0.5, 0.6 and 0.75 build; 0.9 is this;
0.99 is a `Join` refusal that stands as an abort, and did before; 1 and
beyond escalate. The same poses refuse so at 1.37e-12, and at 1e-6 a brick
whose edge runs up along the rim joins them. The square loft builds at 0.9.

## What is known

- The join's record (`Incidence::along`, `crates/topo/src/boolean/ops.rs`) is
  right within the band: the chord it names a copy of the rim stands 1.09
  zeros from it at one joint of the result. With the record unread the
  refusal is `DivisionUnread` again.
- One half-edge gets no pcurve at all. That is a definite finding, so the
  abort is not only an in-band reading that stands as one.

Not traced: why that joint gets no pcurve. Start there.
