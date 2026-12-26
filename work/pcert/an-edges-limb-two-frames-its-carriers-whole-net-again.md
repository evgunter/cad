---
id: an-edges-limb-two-frames-its-carriers-whole-net-again
kind: issue
title: Limb 2 of a spline edge frames and hulls its carrier's whole net at every certification, however short the edge
status: open
opened: 2026-12-24
priority: P2
cost: M
---


Found by the sweep of `a-nets-speed-table-is-rebuilt-on-every-ask`
(2026-12-24): readers whose work, and not only whose answer, grows with
the stored net where the edge is a short span of it.

## What

`pcurve_cache::Limb2Net::of` takes `net.domain()` for a spline carrier,
whatever window it is given, and `carrier_net::framed_carrier_net` frames
every control of it in interval arithmetic. `twin_span_hulls` then hulls
every knot span, and only `projected::window_of` keeps the parts the
window meets. The rounds' memo (`limb2_memo`) is keyed by the window, so
the next edge on the same net frames it again. The hulls themselves are
held (`span_memo`, keyed by the framed net and not by the window), so they
are derived once a net while the memo keeps them.

## Measured

Callgrind, `--release`, `f64`: an edge over four knot spans in the middle
of an arc on a plane and a cylinder, an unweighted cubic with triple
knots, through `EdgeCurve::certify`. 10⁶ instructions:

| spans of the net | first edge, both operands' limb 2 | next edge on the net, limb 2 | next edge, whole certify |
|---|---|---|---|
| 32 | 4.1 | 0.9 | 2.5 |
| 512 | 65.0 | 14.3 | 18.0 |

On a cone ∪ a rod whose section leaves through the cone's base,
`limb2_offset_sup` is 1.9 × 10⁹ of 66.1 × 10⁹ instructions.

## What a fix has to weigh

A net restricted to the spans the window meets costs what the edge costs.
But it is another net to `span_memo`, so edges over the same spans of one
carrier would share only where their span ranges agree; and `NetSize`
(`width`, `extent`) would be the restriction's, which moves the margin a
reading is cleared by (down, so towards clearing). So it changes a
reading, and not only a cost. Framing once a carrier and operand, held as
the hulls are, would take the next edge's part and move nothing.

## Read 2026-12-26 (nothing run)

Does a round over a net read the window at all? By reading, no, off one
chart. `Limb2Net::of` gives a `Curve3::Nurbs` its own `net.domain()` and an
empty grid, and `Limb2Net::round` reads the carrier, that domain, the breaks,
the frame, the twin, the locus and the parts: neither the window nor the
band. The window enters a net's round in two places only: the choice of the
nappe (`projected::face_locus`, at the window's middle), whose answer is the
`Locus` already in `limb2_memo::operands`, and `apex_grading`'s breaks on a
`Surface::Spindle`. The window and the band are read after the round, by
`offset_cleared` and `offset_rounds`.

So `limb2_memo::Key::of`, which adds the window and the band to the
operands, is stricter than a net's first reading (`Parts::ByTurn`, no cuts)
needs. A key without them for a `Nurbs` carrier off a `Spindle` would let
the next edge on the net take the held hull, framing included, with every
reading the same. Later rounds share only where their cuts agree. It does
nothing for the first edge, and building the key still walks the net.
