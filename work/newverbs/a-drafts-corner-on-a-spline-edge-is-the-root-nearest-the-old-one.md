---
id: a-drafts-corner-on-a-spline-edge-is-the-root-nearest-the-old-one
kind: issue
title: A draft's corner on a spline edge is the root nearest the old one, not the first that it travels to
status: open
opened: 2026-12-27
priority: P2
cost: M
---

An offset lands a corner on a held spline edge at the first root that the
corner travels to (PR 11177, `offset_derive::travel`), since a plane can
meet the whole stored section in places that no edge runs through. A draft
does not: `replace_face::solve_corners` asks for the travel only of a surface
that is offset (`MovedSurface::offset_from`), and seeks a turned plane's root
beside the old corner.

`travel` reads which way the corner goes from the shift between the two
planes' origins. That is one height all over a plane that keeps its normal,
and says nothing of one that turns about a line in itself. A turned plane's
way is the sign of its height over the old corner, and is none at a corner
on the hinge. Where two walls turn at one corner their common line turns
too, so `common_line_shift` does not hold either.

By reading the code, what a wrong root gives is a refusal
(`VertexDisagreement`, or an edge that runs backwards), as it was for the
offset. No draft that refuses so is known.
