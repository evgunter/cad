---
id: no-row-checks-which-box-and-extent-a-search-hands-its-certificate
kind: issue
title: No row checks which box and extent the public SSI doors hand a march's certificate
status: open
opened: 2026-12-24
priority: P3
cost: E
---


Left by PR 10303. `geom-brep`'s
`locus_certificate::tests::a_marched_certificate_holds_its_searchs_box_and_extent`
calls `LocusCertificate::searched` itself, with a lane and an extent of
its own. The two callers that serve the SSI doors, in
`crates/geom-brep/src/ssi.rs` (the `certify::Limbs::All` arm) and
`crates/geom-brep/src/ssi/ends.rs`, could hand it another box or extent
and no row would go red.

**Done when** a row marches through a public door, and goes red where
either caller hands a wrong box or a wrong extent.
