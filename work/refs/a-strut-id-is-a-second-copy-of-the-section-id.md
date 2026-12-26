---
id: a-strut-id-is-a-second-copy-of-the-section-id
kind: issue
title: a strut id is a second copy of a section id at every layer, and a third minted id would be a third
status: open
opened: 2026-12-24
priority: P3
---


`StrutId` names a strut of a loft's match as `SectionId` names a section of
the loft, and is written out beside it at every layer:

| Layer | For a section | For a strut |
|---|---|---|
| the id, and the fault at an edit door (`node.rs`) | `SectionId`, `SectionIdFault` | `StrutId`, `StrutIdFault` |
| the check at the edit door (`edit.rs`) | `check_section_ids` | `check_strut_ids` |
| the check at the load door (`persist/check.rs`) | `SectionIdBreak` | `StrutIdBreak` |
| the split's and the inline's map (`refactor.rs`) | `SectionMap`, `Unmapped::Section` | `StrutMap`, `Unmapped::Strut` |
| a name's rewrite (`names/role.rs`) | `SegRewrite::section` | `SegRewrite::strut` |
| the numeral in a sentence (`spoken.rs`) | `section_numeral` | `strut_numeral` |

(All under `crates/editor-core/src/`.) The two rules are one: an id minted
for an entry of a list on one node, kept by an edit that names it, refused
where it is repeated or another node's. Python's tags for the faults follow
the copies.

Wanted, before a third such id is minted: one type or trait for an id of a
node's list, with the fault, the break, the map and the check written once
over it. A step id is not the third: its fault answers other shapes
(`step-id-faults-span-three-doors-and-seg-rewrite-defaults-pass-step-ids`).
