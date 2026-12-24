---
id: a-general-bands-reach-has-no-axis-to-be-read-in
kind: issue
title: The reach and the strip clearance of a band about a general spine: they are read today in one meridian sheet about an axis
status: dispatched
opened: 2026-12-24
priority: P0
cost: M
parent: a-fillet-along-two-crossing-cylinders-refuses
blocked_on: [a-blends-validity-is-read-over-its-growth]
branch: canal/reach
---


Predicate 2 reads a band's region against every other face in one
half-plane about an axis (`blend/reach.rs`, `circular_reach`), and the
strips beside the band by a radius or a height (`blend/surgery.rs`,
`StripLevel::of`). A general band has neither. Its region is what the
sections sweep as the length grows, so it is boxed by pieces of (station,
length). A face not shown clear refuses as a bound.

## Done when

Both witnesses are shown clear, a third hole drilled close to the seam
refuses, and nothing that crosses the band is passed.
