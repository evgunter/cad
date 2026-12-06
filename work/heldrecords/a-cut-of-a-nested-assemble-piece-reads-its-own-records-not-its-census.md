---
id: a-cut-of-a-nested-assemble-piece-reads-its-own-records-not-its-census
kind: issue
title: A boolean distributed over a ⊔ cuts each nested ⊔ piece with that piece's own records, not the touches its census kept
status: closed
closed: 2026-12-06
opened: 2026-10-29
priority: P1
cost: M
branch: heldrecords/nested-cut
refs: [5999, a-finished-body-holds-its-contact-records-at-every-door]
---


Found by PR 5999's fix pass, folding a boolean operand's records into
its carry (`Carry::kept`, `crates/editor-core/src/eval/carry.rs`). This
is read from the code; no row witnesses it yet.

## What

A boolean reads a whole operand's records as that operand's door kept
them: `distribute::Operand::read` and the union/intersect `MemberRead`
take `value.carry.kept(doc, tol)`. That is the census-kept record set,
including the touches the `⊔`'s census recorded between its pieces.

A cut or meet distributed over the operand's pieces is different.
`distribute::Operand::units` (`crates/editor-core/src/eval/wire/distribute.rs`)
takes each piece's carry as the piece holds it. A piece that is itself a
`⊔` therefore brings only its members' records, never the touches its own
census recorded between them. `units` takes no document, and the census
needs one to run. So a meeting inside a nested `⊔` piece reaches that
piece's boolean unrecorded, where the same `⊔` read whole reaches its
boolean recorded.

## Done when

A row: `((bolt ⊔ plate) ⊔ c) − t` must decide the seat the same way
`(bolt ⊔ plate) − t` does, with `t` clear of the seat. The likely fix
is for `units` to take the document and use `Carry::kept` per piece.
That would make a cut run a nested census it does not run today, so the
row should state that cost.

## 2026-12-06 — re-read against main, and what the row found

Since PR 7124 a `⊔`'s census records live on its finished body, so a
nested `⊔` piece's body already holds the touches its census recorded,
and a cut takes them with the body: what is above is gone as written.
`distribute::Operand::units` still takes each piece's carry unkept, but
a piece that holds pieces is never taken whole — `subtract_from` and
`combine_members` recurse into its units, cut or meet each, and
assemble what they made with a census of their own at the boolean's
door (`distribute::assembled`).

The row (`intent_dprime3_assemble_product_slot`'s
`a_boolean_over_a_nested_seat_decides_it_as_over_the_seat`) found two
defects there instead. The outer `assembled` re-cited a nested piece's
census-minted record onto the piece's own rows and panicked
(`unreachable!`, "a piece's record cites its row 0, though its boolean
decided 0") on `((bolt ⊔ plate) ⊔ c) − t` and its `∩` twin, in both
member orders. And no reader reported that nested census: the at-rest
gathers read a door's own census only, so the seat would have gone
unreported where `(bolt ⊔ plate) − t` reports it. Both are fixed on the
same branch: a value's census rows are numbered after its pieces' own
rows, each nested census's in piece order and then its own
(`product::Census::span`), and `assemble_gathers` reports every census
at a door, the ones held in its pieces included (`Census::nested`).
