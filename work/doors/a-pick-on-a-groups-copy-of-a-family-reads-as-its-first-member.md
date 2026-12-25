---
id: a-pick-on-a-groups-copy-of-a-family-reads-as-its-first-member
kind: issue
title: A pick on a group's copy of a family reads as the family's first member, and three smaller readers beside it
status: open
opened: 2026-12-25
priority: P2
cost: E
---

Found in the second look at PR 11039 (a split of each member), and older than it. Where a node's value is a family, a drawn body is addressed by an index that says the member. Three readers in the viewer take the output's port for that index, which is the first member's.

1. **`group::body_picked`** (`crates/viewer/src/group.rs:497`), demonstrated. A group lists a family and the product shows a copy of the group. A pick on any member's piece of that copy answers body 0. For a split of each member, a pick on member 2's upper half (body 4) answers 0, and on its lower half (body 5) answers 1. The Properties pane hands that body to `product_act`, `AddToProduct` and `TakeFromProduct`. No wrong effect was found: in the two set-ups tried, a group less its first member, and a family less its first member beside a group of the whole, the wrong and the right index got the same offer and the same refusal (`InTheProduct`).
2. **`cell_selection`** (`crates/viewer/src/frame.rs:3268`), by inspection. A button of a Checks row that names a face or an edge read off a family selects it on the first member (`world::read_body`).
3. **The mate seat's reading** (`crates/viewer/src/placement.rs:1755`), by inspection. A selection read by a plain variable of a family is said as on the first member's body.

**Beside them, a half that is drawn as nothing with nothing said**, demonstrated. The product lists only the `above` of a split whose plane misses every body, so that half is empty. The picture draws nothing for it, `PickIndex::undrawn` is empty, there is no badge, and the product gathers. It is so for a split of one body and for a split of each member. An empty body draws nothing by rule (`NodePick::build_all`); what is missing is a word to the person whose product lists it.

**Closes when** a pick on a piece of a group's copy answers the member picked, with a row on a family and one on a split of each member; the other two readers name the member they are about, or are shown never to meet a family; and an entry of the product that shows only empty bodies is said.
