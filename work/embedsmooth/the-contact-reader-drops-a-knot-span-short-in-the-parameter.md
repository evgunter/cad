---
id: the-contact-reader-drops-a-knot-span-short-in-the-parameter
kind: issue
title: The contact reader drops an end knot span shorter than ε in the parameter however long it is in space, and calls a mixed edge a crease
status: closed
opened: 2026-12-23
closed: 2026-12-23
pr: 10049
branch: boxfinish/a-short-knot-span-is-read
priority: P1
cost: E
refs: [9843]
---

Found by PR 9843's review, and older than that PR: measured with the same answer on its merge base `df069a951`, whose `contact.rs` is main's at `87a6aec59`.

`net_pieces` (`crates/geom-brep/src/contact.rs`) asks where each knot span of a shared row lies against the edge's ends, and decides it as `contact_row_span` by handing `Margin::of` a **difference of parameters** with the linear band. A parameter is no length. So a span at an end of the edge that is shorter than ε in the parameter is skipped as a sliver that its neighbour reads, however long it is in space, and nothing reads it.

**The wrong answer.** Two walls hold one net along a row of degree 1, a metre long over each of two knot spans, the last of them ε/2 long in the parameter. The sine is +0.447 on the first span and −0.371 on the last. The reader decides one crossing of positive sign over the whole edge (`cross+`), where the edge is mixed and D1 refuses it. The fixture is written by hand: no body that this kernel builds is known to have such a chart, and a file could state one. That is why the row is P1 and not P0.

**It also reads a touch that is none** (measured by the second review, on main too): knots `0, ε/2, 1` at degree 1, the skipped span half a metre long, and one wall leaning from 45° to flat over it: the answer is `Touching`. Row: `review_a_span_short_in_parameter_and_long_in_space_is_read` at `1c9ee8683` (branch `review/boxed-loft-2`).

**The row**, red: `a_short_knot_span_at_an_end_is_read` in `crates/geom-brep/src/contact_attack.rs` at `766f50ca112852af28f1b4cc60a8c03849308613` (branch `review/boxed-loft-1`).

**What closes it.** The place of a span's end against the edge's end is a distance along the row, so it is decided as one: the parameter difference at a certified bound on the row's speed over that stretch. The other places that hand a parameter difference to a linear band in this module are to be looked for at the same time.

**Closed** by placing each span by length. Its part within the edge, times the row's greatest speed over
it (`NurbsCurve3::span_speed_upper_bounds`), bounds from above how long the edge runs on it, and a span is left
out only where the sum of those out to the edge's end is within the band. What of a read span lies outside the edge is
placed the same way, so no piece runs past its own knot. `contact_row_way`, which handed the linear band the image's
rate, reads the length the edge runs, signed. The margin sites of `contact.rs` and `edge_wedge.rs` hold no other such one.
