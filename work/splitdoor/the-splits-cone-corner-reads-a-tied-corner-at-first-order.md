---
id: the-splits-cone-corner-reads-a-tied-corner-at-first-order
kind: issue
title: The split's cone corner reads a corner whose two sides leave along one ray at first order, where a whole turn but a horn reads as holding nothing
status: closed
opened: 2026-12-03
priority: P3
cost: E
pr: 8097
branch: embedcorner/tied-vertex
closed: 2026-12-03
---


## Closed

Consolidated into CENSUSREAD's
`work/censusread/a-census-overlap-corner-reads-a-tied-corner-at-first-order.md`,
one row for both callers of `validate::wedge_holds_named` that read a
tied corner at first order (this one, `splitting/section_cones.rs`
under `CONE_CORNER`, and the census's overlap corner), on PR 8097's
dual review.
