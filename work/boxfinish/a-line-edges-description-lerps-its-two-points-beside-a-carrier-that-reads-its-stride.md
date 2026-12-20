---
id: a-line-edges-description-lerps-its-two-points-beside-a-carrier-that-reads-its-stride
kind: issue
title: A line edge's description lerps its two points while its carrier reads the line's recorded stride, so the edge holds the line twice
status: closed
opened: 2026-12-13
closed: 2026-12-20
priority: P1
cost: M
branch: boxfinish/line-edge-one-spelling
pr: 9641
refs: [a-door-reading-the-minted-axis-loses-identities-with-quotient-minted-partners]
---


Filed by BOXFINISH's line-pair lane (2026-12-13), from
`a-door-reading-the-minted-axis-loses-identities-with-quotient-minted-partners`,
whose agreed final state names "the edge's own description
(`start + t·director`, `t` in `[0, length]`)" among the readers of a
line's pair.

## Finding

A swept line edge carries two spellings of one line. Its carrier reads
the line's recorded stride (`sweep::swept::placed_segment_spec_about`,
the line arm: `Curve3::line(q_from, place.direction(stride.director()))`
over `[0, stride.length()]`). Its description does not: it is
`MappedSource::PlacedSegment` over `geom_brep::SketchSegment::Line { a, b }`
(`sweep::swept::sketch_segment`), which evaluates `a.lerp(b, s)` at
`s ∈ [0, 1]` (`geom_brep::mapped::SketchSegment::point`). The two agree
at the ends as forms only through the mint (`a + length·director` is
`b` along an axis; through `√X² = X` on the chord's quotient), and in
between they are two parameterizations of one line.

## Why it was not moved with the pair

`SketchSegment::Line` is `geom-brep`'s, and its `{ a, b }` is read
outside the sweep: `topo` (`offset_axial`'s line arm, `replace_face`'s
re-described rims), `step-import`'s `adopt`, `sweep::skin`, and some ten
test files build or match it. A description is a split edge's endpoint
authority (`SketchSegment::point` is exact at `s = 0` and `s = 1` by
the lerp), so moving it to `start + t·director` changes what a split
edge's ends are as well as what every one of those readers takes in.
That is its own unit, sized by its readers.

## The sentence it leaves untrue

The agreed final state's "Every reader reads the pair and none reads
the two points: … the edge's own description (`start + t·director`,
`t` in `[0, length]`)". Today a swept line edge's carrier reads the
pair; its description reads the two points.

## Endpoint authority, today and after the line pair

A split edge's ends are its description's: `SketchSegment::point` at
the range's ends (`MappedCurve::eval`), the lerp exact at `s = 0` and
`s = 1`, so the authored vertices. The line pair did not move that. What
it moved is the carrier: before it, `UnitVec2::chord(b − a)` (unit and
norm from one read); after it, the side's stride. On the quotient arm
those are the same arithmetic. On the axis arm the stride holds the
exact axis and the other component signed, where the chord read gave
the quotient and `√(x²)`. The carrier's end against `b` is held by
`sweep` `swept::tests::a_placed_lines_carrier_ends_at_its_far_vertex_from_the_minted_stride`
(within rounding at `f64`, enclosing at `Interval`, `Zero` with no rule
and no numeric decision at `Sym<Interval>` on the axis arm).

## The description's readers (production, at the line pair's merge)

Pattern `SketchSegment::Line` over `crates/*/src`. Its blind spot is a
reader through `SketchSegment::point`/`MappedCurve::eval`, which
interpolates by construction.

| site | reads `a`, `b` to |
|---|---|
| `geom_brep::mapped::SketchSegment::point` | only-interpolates (the lerp: the endpoint authority) |
| `sweep::skin::segment_curve`, the line arm | **derives** an extent (`a.distance(b).structure_positive()`, the zero-length gate) and lays a degree-1 NURBS through the two points |
| `topo::offset_axial` (`PlacedSegment` re-described from moved ends) | only-interpolates (rewrites `{ a, b }` from the edge's placed ends) |
| `topo::replace_face::move_mapped_endpoint` | only-interpolates (moves one end, reads the other by `eval`) |
| `topo::transform`, `topo::split`, `topo::replace_face` (`PlacedSegment` carried) | only-interpolates (passes the segment through) |
| `geom_brep::certify` (`PlacedSegment` evaluated) | only-interpolates (samples by `eval`) |
| `sweep::swept::sketch_segment` | writes `{ a, b }` from the swept segment's vertices |
| `step-import::adopt` | writes `{ (t0, 0), (t1, 0) }` from an adopted carrier's frame |

## What would close it

The description of a swept line holds the line's stride
(`SketchSegment::Line { a, stride }` or a variant beside it), evaluated
as `a + (s·length)·director`, with each reader above moved; a row that
reads a line edge's description and its carrier at one parameter over a
box and finds them one form.

## 2026-12-20: re-taken after the two doors

**STANDS.** Neither door touches it: from the line pair's merge
(`e60d1d2db0`) to main `3cee88e99a`, `geom_brep::mapped`
(`SketchSegment::Line { a, b } => a.lerp(b, s)`, mapped.rs:123) and
`sweep::swept` (`sketch_segment`, swept.rs:658, writes `{ a, b }`;
`placed_segment_spec_about`, swept.rs:839, lays the carrier on the
stride) have no diff. The read door changes what a read of the two
spellings' difference answers, not that the edge holds the line twice.
The closing row (a description and a carrier read at one parameter
over a box and found one form) is not written, so there is no number to
re-take.

**The smallest unit that would close it** is the row's own: a
`SketchSegment::Line` that holds the stride (`{ a, stride }` or a
variant beside it), evaluated as `a + (s·length)·director`, with the
readers in the row's table moved (`sweep::skin::segment_curve` is the
one that derives from the two points; the rest pass or interpolate),
and the closing row. No design fork beyond the row's: the endpoint
authority moves from the lerp's exactness at `s = 1` to the stride's
mint, which the line pair already pins
(`a_placed_lines_carrier_ends_at_its_far_vertex_from_the_minted_stride`).
