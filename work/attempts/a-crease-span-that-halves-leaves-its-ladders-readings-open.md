---
id: a-crease-span-that-halves-leaves-its-ladders-readings-open
kind: issue
title: A crease's span that is halved and then carried leaves its cell ladder's undecided readings open, so a loft cut by a wavy wall's edge certifies nowhere
status: closed
opened: 2026-12-25
closed: 2026-12-26
priority: P1
cost: E
---

From the review of PR 11030, which found 132 to 438 `WedgeChartRead::Span` open at
`f64` on every cut of a cubic loft of four sections, and 18 to 84 on three.

**What it is.** `geom_brep::WedgeWalk::carry` reads whether a crease keeps its sign
over a span, on a ladder of three cell sizes. A span that no size carries is
halved, and each half is carried on its own. The three readings that did not carry
it stayed on the record, though both halves then did. A print at each reading,
over the reviewer's 54 documents at ε = 1e-9: **three open for each span halved,
and nothing else**, which gives every count of the review exactly (60, 61, 66, 67,
72, 78, 84, 85, 90, 91 and 96 in its list). A span that a finer size carries left
nothing already.

**What it does not buy yet.** Eight of the eleven documents leave nothing else open
at `f64`. Their boxes were not driven here; a loft's cut refuses `NoMarch` over a
box where a plane meets a spline wall
(`a-lofts-flat-wall-is-a-spline-so-no-plane-cuts-it-over-a-box`).

**The cure**, in `covers` and `carry`. A span's readings go on the record only
where the span is refused, by its own caps or in a half. And a span that is
carried leaves one verdict, however it was cut: a box halves a span that its
member carries whole, and with the pieces' verdicts on the record the leaf was
refused as parted, at once, where the open readings had it split. With it the 54
documents leave none open.
