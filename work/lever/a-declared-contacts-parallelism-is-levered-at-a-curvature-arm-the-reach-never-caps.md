---
id: a-declared-contacts-parallelism-is-levered-at-a-curvature-arm-the-reach-never-caps
kind: issue
title: A declared contact's parallelism is levered at 1/|κ_rel|, an arm the faces' reach never caps
status: open
opened: 2027-01-02
priority: P2
cost: M
---
Where a declared contact's second order is definitely positive, the
Boolean's contact table decides its first-order tangency at `1/|κ_rel|`
(`crates/topo/src/contact_verify.rs`, `tangent_pass`, through
`geom_brep::TangentJet::parallelism`), and takes no lesser arm where the two
patches run less far than that. Two faces that run a short way from the
contact are then refused on a displacement that they do not reach.

It is the shape that Ev ruled on for an edge's certificate (PR 9727: the
check holds `sin θ·min(R, 1/|κ_rel|)`, `R` the narrower face's run across the
edge), read at a contact between two bodies. The ruling's words are about an
edge. What is open is whether it carries here, and what `R` is at a contact.

The two share one method, so a cap put inside it reaches both. The row
`the_table_and_the_edge_certificate_read_one_separation_and_one_parallelism`
pins that they agree.

No body is known. A cylinder of radius 1 in line contact with a strip 0.05
wide, 15 ε to 19 ε off tangent, is where to look first.
