---
id: a-lofts-leaf-takes-another-certificate-for-an-edge-than-its-witness-and-is-refused-as-parted
kind: issue
title: A loft's leaf certifies an edge by another route than its witness, and is refused as parted
status: open
opened: 2026-12-24
priority: P2
---

`loft_prism`, one variable moved ±1e-3 (ε 1e-9, read by
`what_each_variable_answers`, `CORPUS_DOC=loft_prism`, on the branch of
PR 10503): variables 8, 10, 24 and 25 of its 26 are refused
`Parted { at: Choices(Step { step: 784 }) }`, at the loft. The other 22 stop
undecided there. No Boolean is in it, so it is none of the pair walk's.

The two records agree up to three `PlacementRead::SpanCovered`. Then:

| witness | leaf |
|---|---|
| `PcurveInterval::Meter` Positive | `SessionBoxRead::Reach` Positive |
| `PcurveInterval::Forward` Positive | `CertifyRead::NurbsSpanMeter` Positive |
| `EnvelopeRead::MapResidual` Zero, … | `IntervalSpan::Forward` Positive |

So the witness goes on to meter an image over its interval, and the leaf goes
on to the next edge's certificate without it, with nothing left undecided.

**Not traced**: which reader chooses between the two, and what it read over
the box. A reading that was undecided and dropped would do it, which is this
program's class.
