---
id: a-strut-id-is-a-second-copy-of-the-section-id
kind: issue
title: each kind of minted id is wired by hand through every door, a copy of the last
status: open
opened: 2026-12-24
priority: P1
cost: M
design: true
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

**The id of an import's file is the third** (`FileId`, `import.rs`): a
`FileIdBreak` at the load door, a `FileMap` with `Unmapped::File` and a
`SegRewrite::file`, and a refusal of its own in each of the split, the inline
and the flatten, beside the strut's (`NameOnReplacedFile` beside
`NameOnDroppedStrut`). `carry`, `remap_name` and their callers take the maps
one by one, under `#[allow(clippy::too_many_arguments)]`, beside a `NameMaps`
that groups them. Its rule is the same one, of a node and not of an entry of
its list. A text's characters (`CharId`, `text.rs`) are a fourth kind in the
mint log, and no name spells one.

Wanted, before the next such id is minted: one type or trait for an id of a
node's list, with the fault, the break, the map and the check written once
over it. A step id is not the third: its fault answers other shapes
(`step-id-faults-span-three-doors-and-seg-rewrite-defaults-pass-step-ids`).
