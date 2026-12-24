---
id: the-lists-of-implicit-partner-kinds-beside-implicitforms-own
kind: issue
title: Lists of implicit partner kinds are kept by hand beside ImplicitForm's own
status: open
opened: 2026-12-23
priority: P3
cost: E
---

Filed by the tangent-end unit (`sectarms/nurbs-cone-arm-3`), from PR
9817's review.

`ImplicitForm::kind` (`crates/geom-brep/src/ssi/residual.rs`) is the one
test of which surface kinds an implicit partner is minted from. The boolean
still spells the same five kinds by hand, twice, to route a spline face
against one (`crates/topo/src/boolean/section_cert.rs`, `classify_known`'s
`S::Nurbs(_) | S::Approx(_)` arm), and falls through to
`Section::Intractable`. A kind added to `ImplicitForm` would certify in
`geom-brep` and refuse here as a pair with no arm, with nothing failing.

`ImplicitForm::kind` is crate-private, so folding the list needs a public
test in `geom-brep`, or a match with no wildcard here.

Beside it, the cone partner's rows
(`pair_section/spline_implicit/curved/cone_rows.rs`) and the other
partners' (`curved/rows.rs`) are parallel files that state several of the
same properties by kind. A row over all the partners, as `rim_rows.rs`
runs, would keep them together.
