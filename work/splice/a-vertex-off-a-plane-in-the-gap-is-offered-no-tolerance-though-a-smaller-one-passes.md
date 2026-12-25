---
id: a-vertex-off-a-plane-in-the-gap-is-offered-no-tolerance-though-a-smaller-one-passes
kind: issue
title: a vertex, or an edge's end, in the band's gap of a planar face is told only to move the parts, where a smaller tolerance passes too
status: open
opened: 2026-12-25
priority: P3
cost: M
refs: [valued-offer-raised-at-a-loops-first-in-band-reading-is-not-the-binding-one, an-end-refused-in-the-bands-gap-reads-the-crossing-lever-not-the-ends]
---

Filed from the review of PR 10851, 2026-12-25.

## The finding

`Coincide::VertexOnFace` ends in the bare lever *move the parts so they
clearly meet or clearly stand apart there*
(`Coincide::ending`, `crates/topo/src/boolean/refusal_routes.rs:683`).
An edge's end in the gap of a planar face asks the same question, so it
ends the same way. On a curved wall the question is
`Coincide::VertexOnCurvedFace`, which offers a tolerance.

The review of PR 10851 stood a cube's corner over a planar face at 9.95,
9.6 and 1.05 zero bands, and in each the operation passes at a smaller
tolerance that the refusal does not mention.
`offer_rows::vertex_hovering_over_a_face` executes such a pose too: its
withdrawn offer is recorded `Withdrawn(Because::Passes)`.

## Why it is so

The offer was withdrawn on purpose. The sweep refuses at the first vertex
it reads in band, whose margin need not be the binding one, and
`offer_rows::corner_turned_on_a_corner` is a pose whose offered tolerance
meets the same question again. The TOPO row
`valued-offer-raised-at-a-loops-first-in-band-reading-is-not-the-binding-one`
holds that finding, and the two ways out: read every vertex before the
refusal and offer the least margin, or withdraw the offer.

## What would close it

A ruling on the policy: either the plane's question reads every vertex
and offers the value that binds, for the vertex and the end alike, or the
withdrawal stands and this row says so. Whether a curved wall's offer has
the same fault (another vertex binding harder) is not checked, and the
two questions should end by one policy.
