---
id: a-lone-slides-span-verdict-is-its-headings-unlevered-mint
kind: issue
title: A lone carried slide beside an oblique axis mate is admitted by its heading's POSE_UNIT_NORM mint, unlevered, where every other span verdict is levered over the session box
status: open
opened: 2026-12-20
priority: P2
cost: E
---


Found by the review of PR 9624 (`msolve/one-slides-span-decision`).

## What

`mate::value::span` (`crates/editor-core/src/mate/value.rs`) answers
`Span::Lone` for one direction with no decision of its own. For a lone
carried slide beside an axis mate whose `n` is no target axis (off a
frame lane, `Chart::frame_lane` false), the admission is made earlier,
in `Chart::slide_direction`'s `Coord::Slide(Some(_))` arm: the slide's
part along `d` (`Chart::part_left`) is minted by
`UnitVec3::new(_, topo::query::POSE_UNIT_NORM, band)`, which refuses
`SlidesDoNotSpan` where the part's length is not decided nonzero. That
mint is the span verdict for the lone slide, and it is decided against
a unit length in the band, not levered.

Every other span verdict is levered over the session box
(`slide_lever`, `MATE_SLIDES_INDEPENDENT` via `Margin::levered_at`),
which is what DESIGN.md `[placement.values]` asks: the written slides'
span is "decided at the placement … over the session box, since the
freedom ranges wherever the copy may stand". A lone slide's part along
`d` is a direction (a length-free quantity) as the two- and
three-direction determinants are, so the lever ought to apply the same
way; today a lone slide nearly across the axis is admitted down to the
unit band while a pair at the same tilt is refused at the levered band.

## Owed

Decide whether the lone slide's admission is levered over
`slide_lever()` like the others: a span verdict (`MATE_SLIDES_INDEPENDENT`
on the part's length, levered) decided before the mint, or a reason in
the code why the unit mint is the right band for one direction. Pin the
band edge both ways (a lone carried slide at tilt just inside and just
outside the levered band). A read direction's lone slide goes through
the same mint after its stand-off (`MATE_READ_SLIDE_WITHIN`); say whether
it follows.
