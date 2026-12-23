---
id: a-declared-contacts-parallelism-is-levered-at-a-curvature-arm-the-reach-never-caps
kind: issue
title: A declared contact's parallelism is levered at 1/|κ_rel|, an arm the faces' reach never caps
status: open
opened: 2026-12-23
priority: P2
cost: M
---


## Finding

Where a declared contact's second order is definitely positive, the
boolean's contact verifier decides its first-order tangency as
`Margin::levered_inv(jet.sin_theta, jet.kappa_rel.abs())`
(`crates/topo/src/boolean/contact_verify.rs:854`,
`contact_tangent_parallel`): the sine over `1/|κ_rel|`, with nothing
taking the lesser of that arm and how far the two patches run. Two faces
that run less than `1/|κ_rel|` from the contact are refused on a
displacement they do not reach.

It is the shape Ev ruled on for an edge's certification (PR 9727: the
check holds `sin θ·min(R, 1/|κ_rel|)` against the band, `R` the narrower
face's run across the edge), read at a contact between two bodies instead
of an edge between two faces. The ruling's words are about an edge, so
whether it carries here, and what `R` is at a contact (the two patches'
lesser run from it), is this row's question.

No body is known. A line contact of a cylinder of radius 1 with a strip
0.05 wide, 15ε to 19ε off tangent, is where to look first.
