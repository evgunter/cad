---
id: a-piece-that-passes-in-the-bands-gap-is-settled-unread
kind: issue
title: Two pieces that pass in the band's gap are settled unread where their polished pair is at a found meeting
status: open
opened: 2026-12-26
priority: P2
cost: M
---


Found by the reviews of PR 11050 (2026-12-25 and 26). On main too, where a polished
pair in a found meeting's ring is not asked about its pieces at all.

## What is so

A polished pair that stands at a found meeting is taken for it where its pieces
hold no two points within the zero (`strayed`'s first proof,
`crates/geom-brep/src/curve_pair/walk.rs`). Pieces that come within the band's gap
of each other pass that proof, and nothing reads the place. So the answer can stand
beside a place where the two curves are neither met nor clear, with no escalation.

**The form of it that draws showed is cured in PR 11050**: a straight leg of a
creased spline, whose polish ran over its own corner to a crossing on the next
leg. That polish is held to its leg now, and reads the corner. In 80,000 readings of
polylines at the three ε no such answer is left, where 26 were before that cure
and 2 are on main.

**What is left** is a piece whose polish ends at a found meeting without leaving
its own leg. It was shown with a polish put there by hand, on two smooth curves,
and no pose is known to reach it with the walk's own steps.

## What was tried

Leaving every such piece open. It refuses 422 more of 48,000 readings in four
families of ordinary draws, nearly all of which main answers in both orders.

**Closes when** such a piece is read at its own nearest place, or is shown past the
band, at no such cost; with the pose put by hand as a row.
