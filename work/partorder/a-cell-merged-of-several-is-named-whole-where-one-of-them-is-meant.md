---
id: a-cell-merged-of-several-is-named-whole-where-one-of-them-is-meant
kind: issue
title: Where a fold's edge or face is made of several members' cells, a refusal's site names all of them, and a contact at two points is said to be at one
status: dispatched
opened: 2026-12-25
priority: P1
cost: M
branch: partorder/the-cell-that-is-meant
---


Found by reading, while a fold step's rows were held to the halves of a wall that hold
the contact (PR 11244). Main had both before it. The review of
PR 11244 found a third, which has a shape. No test pins any of them.

The third is why this is P1. `unproven_coincidence` tells the user that the wall's far
half "shares one point with" a groove on the other side of the rod. No contact is
there, so nothing that the user writes can prove it.

1. **A refusal's site.** `crates/editor-core/src/eval/site.rs` spells a cell of the
   accumulation as every member cell that it is made of
   (`names::try_member_cells`). Where an earlier cut left a rod's two half walls one
   face, a refusal at a point of one half names the other as well, with that point.
2. **One edge at two points.** A step's vertex on an edge merged of two is held against
   the judged rows by its cells alone (`saying_so`, `eval/wire.rs`). Where a tool's edge
   meets the first of the two at one point and the second at another, both judged rows
   answer for each of the step's vertices. The step then says that the three share a
   point, which no judged row says. A row carries no point that would tell them apart.
3. **No judged row says which half.** One `Subtract` from a rod of radius 3 and height
   4, its halves parting at 0 and 180 degrees, with two tools: a prism that touches the
   wall from inside along the ruling at 90 degrees, and then a disc of radius 3, `z` in
   `[1,1.2]`, whose circle starts at 35 degrees. At the groove's corners the second step
   says that both halves, a face of the groove and the disc's rim meet, and again with
   both faces of the groove. The half from 180 to 360 degrees is not there. Four of the
   step's five rows of three cells or more name it, as the review counted them. With the
   disc cut first, the groove's corner rows name the right half.

   The cells that meet are four or more here, and each judged row is about two members.
   So none names a cell of every slot, and `saying_so` finds none. A pair's row that names
   a half with *some* of the rest would be a weaker witness, and not a sound one: the two
   can meet elsewhere.
