---
id: what-chains-at-the-booleans-door-when-no-record-holds-the-chain
kind: ruling
title: What chains at the Boolean's door when no record holds the chain, and what its output merge does
status: open
opened: 2026-12-05
pr: 8351
---


Raised by the dual review of PR 8330 (the unit that builds PR 7926's
rule and PR 8220's answer), which found a class of valid bodies that
the unit's base builds and its head refuses.

**The body.** Operand A is a long slab whose top leans by 0.3ε per
unit, a short wall, and a long level slab; operand B is a block
standing on the wall's footprint. B's bottom (B2) touches the leaning
top (A1) along one edge and the level top (A11) along the other. Read
over itself, B2 is Zero against each top's record; the two tops part by
15ε at their far ends, so no record holds all three faces. The door as
built chains the two pairs through B2 and refuses all six operations
(`NoRecordHolds`); the base built all six.

**The question.** `[topo.one-record.boolean]` says "The pairs a record
holds chain into sets of faces … a set no record holds refuses the
operation". What ends on one record at the Boolean's door when faces
read one carrier pair by pair and no record holds them all, and what
the Boolean's output merge does with neighbouring faces of the result
that read one carrier on two records.

**What the designers recommend** (three, agreed after two rounds; the
PR's body carries each one's section): only faces that share area must
end on one record. A chain a record holds is as built. In a chain none
holds, a pair whose faces only touch is not glued and moves nothing,
and pairs that share area chain again, refusing where no record holds
such a set. The output merge is the ordinary merge.
