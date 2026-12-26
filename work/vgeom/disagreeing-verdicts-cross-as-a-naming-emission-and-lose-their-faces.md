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

## Read 2026-12-26 (nothing run)

- The same loss has a second arm: `NaryRefusal::ClassRelationsDisagree { a, face_a, b, face_b }` also crosses in `nary_refused` as `NamingError::Emission`. `NaryRefusal::site` (`crates/topo/src/boolean/site.rs`) cites both of its faces, each in its own member, so they would read through `Side::of_input`, not `Side::Accumulated`.
- The faces are already read: `nary_refused` computes `site` through `super::site::read` before its `match`, for every refusal, and these two arms drop the value.
- Does carrying a site have to move the reported kind? By reading, not necessarily. `NodeErrorKind::site()` (`crates/editor-core/src/eval/mod.rs`) reads sites off `Blend`, `Boolean` and `Draft` only, and Python's words come from the class (`C::Naming` is "naming") and `node_inner_kind_tag` (`naming_error_tag(inner)`, `crates/pncad-py/src/tags.rs`). A site held inside the `Naming` arm or its payload, with the class and the inner tag unchanged, would leave both words as they are. The cost is Rust-side: `NodeErrorKind::Naming` is a one-field arm used as a function in many `map_err` calls.
- So the fork as written (a new arm, a changed kind) is one of two shapes; the other likely changes no Python word.
