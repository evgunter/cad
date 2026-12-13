---
id: a-line-edges-description-lerps-its-two-points-beside-a-carrier-that-reads-its-stride
kind: issue
title: A line edge's description lerps its two points while its carrier reads the line's recorded stride, so the edge holds the line twice
status: open
opened: 2026-12-13
priority: P2
cost: M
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

## What would close it

The description of a swept line holds the line's stride
(`SketchSegment::Line { a, stride }` or a variant beside it), evaluated
as `a + (s·length)·director`, with each reader above moved; a row that
reads a line edge's description and its carrier at one parameter over a
box and finds them one form.
