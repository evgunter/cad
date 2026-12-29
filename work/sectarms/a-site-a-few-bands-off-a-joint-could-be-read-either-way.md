---
id: a-site-a-few-bands-off-a-joint-could-be-read-either-way
kind: issue
title: A brick edge 1 to 10 ε off a closed wall's seam refuses, where either reading may give one body
status: open
opened: 2026-12-29
priority: P2
---

## What

A brick's edge that meets a closed spline wall between 1 and 10 ε from the
wall's seam refuses in the intersection, the difference and the union
(`SectionSiteRead::SiteAtJoint`; held by
`a_pocket_cornered_in_the_band_of_the_seam_refuses`,
`crates/sweep/tests/a_closed_spline_wall_cut_across_its_seam.rs`). Whether the
corner stands at the joint is not decided there, and which arc its germ rides
turns on it.

Before the joint was listed, the intersection built at 1.5 ε, and the other two
refused. Nothing asked where the corner stood to the seam.

## What to find out

Whether the two readings give one body to within ε: the corner taken for the
joint, or the joint minted as a vertex of its own beside it, an edge a few ε
long. If they do, the refusal can answer. If the second leaves an edge too
short to certify, it stands.
