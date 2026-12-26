---
id: a-family-read-whole-is-shown-on-its-first-member
kind: issue
title: A check's button and a mate's seat show a face read off a whole family on its first member, and an empty half in the product is not said
status: open
opened: 2026-12-25
priority: P2
cost: E
---

Found in the second look at PR 11039 (a split of each member), and older than it. Two readers in the viewer show a face read off a whole family on the family's first member (`world::read_body`), and one half is drawn as nothing with nothing said.

1. **`cell_selection`** (`crates/viewer/src/frame.rs:3297`), by inspection. A button of a Checks row that names a face or an edge read off a family selects it on the first member.
2. **The mate seat's reading** (`crates/viewer/src/placement.rs:2225`), by inspection. A selection read by a plain variable of a family is said as on the first member's body.
3. **An empty half that the product lists**, demonstrated on `edce8f6e26`. The product lists only the `above` of a split whose plane misses every body. The picture draws nothing for it, `PickIndex::undrawn` is empty, there is no badge, and the product gathers. It is so for a split of one body and for a split of each member. An empty body draws nothing by rule (`NodePick::build_all`); what is missing is a word to the person whose product lists it.

**Closes when** the two readers name the member they are about, or are shown never to meet a family; and an entry of the product that shows only empty bodies is said.
