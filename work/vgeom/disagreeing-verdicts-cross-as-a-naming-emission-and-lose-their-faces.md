---
id: disagreeing-verdicts-cross-as-a-naming-emission-and-lose-their-faces
kind: issue
title: two disagreeing verdicts cross as a naming emission, so the two faces they glue reach no site
status: open
opened: 2026-11-30
priority: P2
cost: E
design: true
---


Found by `vgeom/node-failure-site`. `nary_refused` (`crates/editor-core/src/eval/wire.rs`)
now reads every n-ary refusal's site through the fold's names, except
`topo::NaryRefusal::VerdictsDisagree { member, face, joining }`: it
crosses as `NodeErrorKind::Naming(NamingError::Emission { what })`,
whose arm carries no site, so the accumulation face and the joining
member's face the kernel cites (`NaryRefusal::site` gives both,
`crates/topo/src/boolean/site.rs`) reach no reader.

Carrying them needs an arm with a site, which moves the refusal's
`NodeErrorKind` arm and so the Python surface's reported kind
(`crates/pncad-py/src/tags.rs`, `node_inner_kind_tag`): a change to how
the API reports node errors publicly, held back from that unit as a
fork. The faces would read through `eval::site`'s `Side::Accumulated`
exactly as a fold step's do.
