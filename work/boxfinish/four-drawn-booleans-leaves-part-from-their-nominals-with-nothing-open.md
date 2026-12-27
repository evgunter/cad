---
id: four-drawn-booleans-leaves-part-from-their-nominals-with-nothing-open
kind: issue
title: Four drawn Booleans' leaves part from their nominal with nothing open, by three readings
status: open
opened: 2026-12-27
priority: P1
cost: M
---

ERROR-DESIGN E6 calls a record that differs with nothing decided the other way a kernel defect, and the drive refuses
the leaf. Four scenes of the draw at 10024a4c109 (`crates/sweep/probes/touching.rs`, ε 1e-9) do so, the same pairs
offered to both runs and the same body built. They stand on `d8e1e723e35` too (our open PRs 11784, 11811, 11821 and
11827). The causes are not looked for.

| seed | scene | the first difference, `f64` against the box | half-width |
|---|---|---|---|
| 1665 | a block less a rod whose rim touches the block's edge, the rod's base boxed | `LinkRead::Wedge` `Zero` against `Negative` | 4.2e-7 |
| 1973 | a rod less a block that touches it at a corner, the rod's base boxed | the same | 5.5e-5 |
| 1555 | a block less a ball centred on the plane of its side, the ball's height boxed | `SpanRead::EndChord` `Zero` against `SpanRead::EndSide` `Positive`; 5,259 decisions against 5,772 | 3.4e-6 |
| 1907 | two like rods end to end, intersected, the first one's height boxed | the box lacks 24 pairs of `CurvedPartnerRead::Hull` and `Coincident`, both `Zero` | 1.5e-6 |

Seeds 1860 (a rod less a block, the rod's height boxed, 3.1e-6) and 6605 (2.2e-6) part by `LinkRead::Wedge` too, and by
nothing else: the box has six `Negative`, six `Positive` and one `Zero` more. They refused over the box until the shared
run was read (`work/boxfinish/a-shared-runs-far-end-is-decided-positive-by-the-boxs-own-width.md`).

In 1665 and 1973 the box has two `Negative` and two `Positive` more a touch, and three `Zero` fewer. So the ends that
the fan reads are other ones, or in another order.

1555 stops at the readings at which the die's corner stops undecided
(`the-dies-pip-refuses-past-ten-micrometres-on-second-order-readings`, ±1e-6 on the x of its corner (0, 0)).

**Closes when** each of the four certifies, or has a row of its own that names its cause.
